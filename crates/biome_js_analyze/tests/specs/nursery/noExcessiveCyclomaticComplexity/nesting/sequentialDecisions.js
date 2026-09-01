// Five sequential decisions score six. Compare with `nestedDecisions.js`, which
// holds the same five decisions nested inside one another and scores the same.
function sequential(a, b, c, d, e) {
	if (a) {
		return 1;
	}
	if (b) {
		return 2;
	}
	if (c) {
		return 3;
	}
	if (d) {
		return 4;
	}
	if (e) {
		return 5;
	}
	return 6;
}
