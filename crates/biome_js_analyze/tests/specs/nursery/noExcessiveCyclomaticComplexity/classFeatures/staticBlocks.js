// Every class static block is a scope of its own. A maximum of one reports each
// block that branches, and the reported score covers only that block.
class C {
	static {
		a || b;
	}

	static {
		c || d;
	}

	// Three: two logical operators in one block.
	static {
		e || f;
		g || h;
	}

	// A block whose only branch sits inside a nested arrow scores one, so the
	// arrow is reported and the block is not.
	static {
		const pick = () => i || j || k;
	}

	// A branchless block opens a scope but never exceeds the maximum.
	static {
		this.ready = true;
	}
}

// A static block inside a function does not contribute to that function: `host`
// scores two for its own operator, and the block scores three.
function host(a, b) {
	class Inner {
		static {
			a || b;
			b || a;
		}
	}
	return a || Inner;
}
