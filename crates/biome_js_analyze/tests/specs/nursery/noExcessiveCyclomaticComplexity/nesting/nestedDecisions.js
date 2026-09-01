// Five nested decisions score six, exactly like the five sequential decisions
// in `sequentialDecisions.js`. Depth carries no penalty of its own, so this is
// six rather than the sixteen a depth-weighted metric would produce.
function nested(a, b, c, d, e) {
	if (a) {
		if (b) {
			if (c) {
				if (d) {
					if (e) {
						return 5;
					}
				}
			}
		}
	}
	return 6;
}
