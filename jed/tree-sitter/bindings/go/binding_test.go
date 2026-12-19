package tree_sitter_jed_test

import (
	"testing"

	tree_sitter "github.com/tree-sitter/go-tree-sitter"
	tree_sitter_jed "sr.ht/~jeron/jed/bindings/go"
)

func TestCanLoadGrammar(t *testing.T) {
	language := tree_sitter.NewLanguage(tree_sitter_jed.Language())
	if language == nil {
		t.Errorf("Error loading Jed grammar")
	}
}
