// The initializer of an `accessor` field is scored as its own scope, exactly
// like an ordinary field initializer, because both run while an instance is
// constructed.
//
// Do not "fix" this to match ESLint or Oxlint. Neither of them opens a scope
// here: ESLint keys its field-initializer code path on the `PropertyDefinition`
// node and never learned about `AccessorProperty`, and Oxlint inherits that
// through the same node distinction. The effect is that both charge these
// branches to whatever code lexically encloses the class, which attributes
// construction-time paths to a function that may never run them. Biome scores
// the initializer separately instead, which is what the cyclomatic measure
// asks for: each component is scored on its own.
//
// `enclosing` is the discriminating case. It stays at 1 here because the
// initializer is pruned from it; under ESLint's and Oxlint's attribution it
// would score 2 and the accessor initializer would not be reported at all.

class Ordinary {
	field = a || b;
}

class WithAccessor {
	accessor field = a || b;
}

function enclosing() {
	class Nested {
		accessor field = a || b;
	}
}
