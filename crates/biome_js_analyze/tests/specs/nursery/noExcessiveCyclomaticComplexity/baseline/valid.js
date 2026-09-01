/* should not generate diagnostics */

// The lowest possible complexity is one, so a maximum of one allows every
// branchless scope.
function declaration() {}

const arrow = () => {};

class Features {
	constructor() {}

	method() {}

	field = 1;

	static {
		this.initialized = true;
	}
}
