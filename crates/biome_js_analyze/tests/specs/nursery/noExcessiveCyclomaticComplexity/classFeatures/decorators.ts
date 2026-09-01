// A decorator is evaluated where the class is defined, not when the member it
// decorates runs, so its branches are scored with the enclosing scope rather
// than with the member.
//
// This fixture pins the split in both directions at once, which is what makes
// it able to catch an inverted boundary. `enclosing` must collect the branches
// from both decorators, `method` must stay at 1, and the field initializer must
// collect only its own branch. Moving a decorator's branches into its member
// would lower `enclosing` and raise `method`, changing two entries here.

function enclosing() {
	class Decorated {
		@deco(a || b)
		method() {}

		@deco(c || d)
		field = e || f;
	}
}
