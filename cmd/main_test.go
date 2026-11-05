package cmd

import (
	"fmt"
	"os"
	"path/filepath"
	"testing"
)

func TestMain(m *testing.M) {
	// Direct go test invocations share the same reusable encoding cache as just.
	cache, err := filepath.Abs(filepath.Join("..", ".cache", "tiktoken"))
	if err == nil {
		err = os.Setenv("TIKTOKEN_CACHE_DIR", cache)
	}
	if err != nil {
		fmt.Fprintln(os.Stderr, err)
		os.Exit(1)
	}
	os.Exit(m.Run())
}
