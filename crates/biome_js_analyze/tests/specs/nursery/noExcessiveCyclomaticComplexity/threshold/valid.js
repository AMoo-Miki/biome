/* should not generate diagnostics */

// Complexity three against a maximum of three: allowed, because the comparison
// is strictly greater than and not greater than or equal to. This is the same
// source as `aboveMaximumIsReported.js`, which is reported at a maximum of two.
function threePaths(a, b) {
	if (a) {
		return 1;
	}
	if (b) {
		return 2;
	}
	return 3;
}
