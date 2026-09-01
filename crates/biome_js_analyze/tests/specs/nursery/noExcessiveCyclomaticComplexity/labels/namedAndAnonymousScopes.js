// A maximum of zero reports every scope, so this fixture records the range each
// kind of scope is labeled with: a name where one exists, and the token that
// introduces the scope otherwise.
function declaration() {}

const assignedExpression = function () {};

const namedExpression = function inner() {};

const arrow = () => {};

const arrowWithOneParameter = (value) => value;

export default function exported() {}

class Named {
	constructor() {}

	method() {}

	get getter() {
		return 1;
	}

	set setter(value) {}

	static staticMethod() {}

	#privateMethod() {}

	["computedMethod"]() {}

	field = 1;

	["computedField"] = 2;

	#privateField = 3;

	static {
		this.ready = true;
	}
}

const object = {
	method() {},
	get getter() {
		return 1;
	},
	set setter(value) {},
	["computed"]() {},
	property: function () {},
	arrow: () => {},
};
