// Only functions, method-like members, class field initializers, and class
// static blocks open a scope. Top-level code is never scored, so the branches
// below contribute nothing and the only diagnostic comes from the function.
//
// Every other fixture asserts this by omission, which cannot fail: adding the
// module root to the scope predicate would make top-level branches reportable
// and no existing snapshot would notice. Here it would add an entry.

if (a) {
}

switch (b) {
	case 1:
		break;
	default:
		break;
}

c || d;

for (const item of items) {
	while (item) {
	}
}

try {
} catch {
}

// The lone scope, at a complexity of 1, which proves the rule is enabled and
// the absence of the diagnostics above is a real result.
function onlyScope() {}
