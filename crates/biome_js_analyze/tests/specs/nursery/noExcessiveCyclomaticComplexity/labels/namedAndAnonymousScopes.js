// A maximum of zero reports every scope, so this fixture records the range each
// kind of scope is labeled with: a name where one exists, and the token that
// introduces the scope otherwise.
function declaration() {}

const assignedExpression = function () {};

const namedExpression = function inner() {};

const arrow = () => {};

const arrowWithOneParameter = (value) => value;

// A bare parameter is a direct child of the arrow, so without an explicit guard
// it would be picked up as the arrow's name and labeled `value` instead of `=>`.
// The parenthesized form above cannot catch that, because its parameter sits
// inside a parameter list where the name search never looks.
const arrowWithBareParameter = value => value;

// `first_token` here is `async`, so this is the only shape where the search for
// the introducing `function` token is what produces the label.
const asyncExpression = async function () {};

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
