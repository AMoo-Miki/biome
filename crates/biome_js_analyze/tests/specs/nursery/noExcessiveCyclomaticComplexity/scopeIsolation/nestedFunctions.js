// A maximum of zero reports every scope, so the diagnostics state each scope's
// exact score and prove that a nested body never reaches the scope around it.

// `outer` scores one: the two branches belong to the nested functions.
function outer(a, b) {
	function first() {
		return a || b;
	}

	const second = function () {
		return a && b;
	};

	return [first, second];
}

// `host` scores two for its own branch only; the nested body scores three.
function host(a, b, c) {
	if (a) {
		return function nested() {
			return b || c || a;
		};
	}
	return null;
}

// A method holding a nested function keeps the nested branches out of its score.
const object = {
	method(a, b) {
		return function () {
			return a ?? b;
		};
	},
};
