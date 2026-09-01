/* should not generate diagnostics */

// Every one of these scopes has a complexity of two, so a maximum of two allows
// them all. If field initializers, static blocks, and methods shared a score,
// the class would be reported.
class C {
	x = a || b;

	static y = c || d;

	method() {
		return e || f;
	}

	static {
		g || h;
	}

	arrow = () => i || j;
}
