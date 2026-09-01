// A computed member name is evaluated where the class appears, so it is scored
// with the enclosing scope. A field's initializer is scored on its own. A
// maximum of one reports every scope here and states its exact score.

// `withValue` scores four: its two operators plus the computed key. The
// initializer is a separate scope scoring two.
function withValue(a, b, x, y, c, d) {
	class C {
		[x || y] = c || d;
	}
	return (a || b) && C;
}

// A computed key on a field without an initializer is still scored with the
// enclosing scope, which is what keeps this at four even though no initializer
// exists to open a scope of its own.
function withoutValue(a, b, x, y) {
	class C {
		[x || y];
	}
	return (a || b) && C;
}

// Two computed keys both land on the enclosing scope: three.
function twoKeys(x, y, z, q) {
	class C {
		[x || y];
		[z || q];
	}
	return C;
}

// A computed *method* name behaves the same way: `withMethod` scores two for the
// key, and the method body scores two for its own operator.
function withMethod(x, y, a, b) {
	class C {
		[x || y]() {
			return a || b;
		}
	}
	return C;
}

// A class expression inside a field initializer: the outer initializer scores
// two for the inner computed key, and the inner initializer scores one.
class Outer {
	field = class {
		[m || n] = 1;
	};
}
