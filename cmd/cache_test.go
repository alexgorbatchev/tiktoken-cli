package cmd

import (
	"context"
	"fmt"
	"net/http"
	"os"
	"os/exec"
	"testing"
	"time"
)

type offlineTransport struct{}

func (offlineTransport) RoundTrip(req *http.Request) (*http.Response, error) {
	return nil, fmt.Errorf("unexpected network request: %s", req.URL)
}

func TestEncodingsUseProjectCacheOffline(t *testing.T) {
	child := os.Getenv("TIKTOKEN_OFFLINE_TEST") == "1"
	if child {
		original := http.DefaultTransport
		http.DefaultTransport = offlineTransport{}
		t.Cleanup(func() { http.DefaultTransport = original })
	}
	for _, name := range []string{"o200k_base", "cl100k_base", "p50k_base", "r50k_base"} {
		enc, err := resolveEncoding("", name)
		if err != nil {
			t.Fatal(err)
		}
		if text := enc.Decode(enc.Encode("Hello world", nil, nil)); text != "Hello world" {
			t.Fatalf("%s round trip: %q", name, text)
		}
	}
	if child {
		return
	}
	// A new process has no in-memory encoding cache. Neither caller cache nor
	// its TMPDIR should receive the downloaded files, even for direct go test.
	scratch, callerCache := t.TempDir(), t.TempDir()
	t.Setenv("TIKTOKEN_OFFLINE_TEST", "1")
	t.Setenv("TMPDIR", scratch)
	t.Setenv("TIKTOKEN_CACHE_DIR", callerCache)
	ctx, cancel := context.WithTimeout(t.Context(), 30*time.Second)
	defer cancel()
	cmd := exec.CommandContext(ctx, os.Args[0], "-test.run=^TestEncodingsUseProjectCacheOffline$")
	if output, err := cmd.CombinedOutput(); err != nil {
		t.Fatalf("offline encodings: %v\n%s", err, output)
	}
	for _, dir := range []string{scratch, callerCache} {
		entries, err := os.ReadDir(dir)
		if err != nil || len(entries) != 0 {
			t.Errorf("test polluted %s: %v, %v", dir, entries, err)
		}
	}
}
