// A maximum of zero reports every scope, so each diagnostic states the
// complexity of a scope that contains no branches at all.
function declaration() {}

const expression = function () {};

const named = function namedExpression() {};

const arrow = () => {};

class Features {
	constructor() {}

	method() {}

	get getter() {
		return 1;
	}

	set setter(value) {}

	field = 1;

	static staticField = 2;

	static {
		this.initialized = true;
	}
}

const object = {
	method() {},
	get getter() {
		return 1;
	},
	set setter(value) {},
};
