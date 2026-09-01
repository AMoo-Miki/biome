// A static field initializer is scored exactly like an instance field
// initializer. A maximum of one reports each one that branches.
class C {
	static x = a || b;

	static y = c ? d : e;

	static many = f || g || h;

	// Instance and static initializers next to one another stay independent.
	instance = i || j;

	static bare;

	// A static field holding a class expression: the outer initializer scores
	// one, and the inner field initializer is its own scope scoring two.
	static nested = class {
		inner = k || l;
	};
}
