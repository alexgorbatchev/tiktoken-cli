package main

import (
	"context"
	"os"
	"os/exec"
	"path/filepath"
	"strings"
	"syscall"
	"testing"
	"time"
)

func testRunner(t *testing.T) (string, string) {
	t.Helper()
	script, err := filepath.Abs("scripts/test-run.sh")
	if err != nil {
		t.Fatal(err)
	}
	root := t.TempDir()
	if err := os.Mkdir(filepath.Join(root, ".tmp"), 0700); err != nil {
		t.Fatal(err)
	}
	if err := os.WriteFile(filepath.Join(root, ".tmp", "sentinel"), []byte("keep"), 0600); err != nil {
		t.Fatal(err)
	}
	return script, root
}

func assertScratchClean(t *testing.T, root string) {
	t.Helper()
	entries, err := os.ReadDir(filepath.Join(root, ".tmp"))
	if err != nil || len(entries) != 1 || entries[0].Name() != "sentinel" {
		t.Fatalf("scratch not restored: %v, %v", entries, err)
	}
	data, err := os.ReadFile(filepath.Join(root, ".tmp", "sentinel"))
	if err != nil || string(data) != "keep" {
		t.Fatalf("unrelated scratch changed: %q, %v", data, err)
	}
}

func TestRunnerCleansSuccessAndFailure(t *testing.T) {
	for _, code := range []string{"0", "42"} {
		t.Run(code, func(t *testing.T) {
			script, root := testRunner(t)
			ctx, cancel := context.WithTimeout(t.Context(), 15*time.Second)
			defer cancel()
			command := exec.CommandContext(ctx, "bash", script, "bash", "-c", `
test "$TMPDIR" = "$GOTMPDIR" || exit 11
case "$TMPDIR" in "$PWD"/.tmp/test.*) ;; *) exit 12 ;; esac
test "$TIKTOKEN_CACHE_DIR" = "$PWD/.cache/tiktoken" || exit 13
mkdir -p "$TMPDIR/nested"
echo scratch > "$TMPDIR/nested/file"
exit "$1"`, "fixture", code)
			command.Dir = root
			output, err := command.CombinedOutput()
			if code == "0" && err != nil {
				t.Fatalf("success: %v\n%s", err, output)
			}
			if code != "0" && (command.ProcessState == nil || command.ProcessState.ExitCode() != 42) {
				t.Fatalf("failure not propagated: %v\n%s", err, output)
			}
			assertScratchClean(t, root)
		})
	}
}

func TestRunnerInterruptStopsChildrenAndPreservesConcurrentScratch(t *testing.T) {
	script, root := testRunner(t)
	ctx, cancel := context.WithTimeout(t.Context(), 20*time.Second)
	defer cancel()
	command := exec.CommandContext(ctx, "bash", script, "bash", "-c", `
trap 'test -f "$TMPDIR/payload" && echo stopped > "$PWD/stopped"; exit 0' TERM
echo scratch > "$TMPDIR/payload"
echo "$TMPDIR" > "$PWD/ready"
while :; do sleep 0.1; done`)
	command.Dir = root
	command.Cancel = func() error { return command.Process.Signal(syscall.SIGTERM) }
	command.WaitDelay = 10 * time.Second
	if err := command.Start(); err != nil {
		t.Fatal(err)
	}
	done := make(chan struct{})
	var waitErr error
	go func() {
		waitErr = command.Wait()
		close(done)
	}()
	t.Cleanup(func() {
		cancel()
		<-done
	})
	var firstScratch string
	for firstScratch == "" {
		data, err := os.ReadFile(filepath.Join(root, "ready"))
		if err == nil {
			firstScratch = strings.TrimSpace(string(data))
			break
		}
		select {
		case <-ctx.Done():
			t.Fatal("child did not become ready")
		case <-time.After(20 * time.Millisecond):
		}
	}
	second := exec.CommandContext(ctx, "bash", script, "bash", "-c", `echo scratch > "$TMPDIR/second"`)
	second.Dir = root
	if output, err := second.CombinedOutput(); err != nil {
		t.Fatalf("concurrent run: %v\n%s", err, output)
	}
	if _, err := os.Stat(filepath.Join(firstScratch, "payload")); err != nil {
		t.Fatalf("concurrent run deleted active scratch: %v", err)
	}
	if err := command.Process.Signal(syscall.SIGTERM); err != nil {
		t.Fatal(err)
	}
	select {
	case <-done:
		if waitErr == nil {
			t.Fatal("interrupted runner succeeded")
		}
	case <-ctx.Done():
		t.Fatal("runner did not stop")
	}
	if data, err := os.ReadFile(filepath.Join(root, "stopped")); err != nil || string(data) != "stopped\n" {
		t.Fatalf("child did not finish before scratch removal: %q, %v", data, err)
	}
	assertScratchClean(t, root)
}
