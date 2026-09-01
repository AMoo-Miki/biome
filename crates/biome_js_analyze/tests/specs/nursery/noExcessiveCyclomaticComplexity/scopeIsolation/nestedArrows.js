// A maximum of zero reports every scope, so the diagnostics state each scope's
// exact score.

// `outer` scores one; each arrow scores two.
function outer(a, b) {
	const first = () => a || b;
	const second = () => a && b;
	return [first, second];
}

// An arrow nested in an arrow: the outer arrow scores one, the inner two.
const curried = (a) => (b) => a ?? b;

// A concise arrow body that is itself a logical expression is scored with the
// arrow, not with the scope that holds it.
function host(a, b) {
	return [1, 2].map((value) => value && a && b);
}

// Deeply nested arrows stay independent of one another.
const nested = (a) => {
	const middle = (b) => {
		const inner = (c) => a || b || c;
		return inner;
	};
	return middle;
};
