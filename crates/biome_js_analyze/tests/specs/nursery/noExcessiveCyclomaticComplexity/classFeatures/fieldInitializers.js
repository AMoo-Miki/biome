// Every class field initializer is a scope of its own. A maximum of one reports
// each initializer that branches, and the reported score covers only that
// initializer.
class C {
	// Two: the initializer's own path plus one logical operator.
	x = a || b;

	// A method between two fields keeps its branches to itself.
	y() {
		return c || d;
	}

	z = e || f;

	// Three: two logical operators in one initializer.
	many = g || h || i;

	// An initializer holding an arrow: the initializer scores one and the arrow
	// scores three, so only the arrow is reported.
	arrow = () => j || k || l;

	// A field without an initializer opens no scope at all.
	bare;
}
