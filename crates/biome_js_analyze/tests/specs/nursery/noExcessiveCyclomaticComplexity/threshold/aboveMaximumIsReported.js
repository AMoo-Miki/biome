// Complexity three against a maximum of two: reported, because three is
// greater than two.
function threePaths(a, b) {
	if (a) {
		return 1;
	}
	if (b) {
		return 2;
	}
	return 3;
}
