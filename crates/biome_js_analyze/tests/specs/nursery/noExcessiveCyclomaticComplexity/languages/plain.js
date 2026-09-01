// Plain JavaScript, including syntax that only a module can use.
export function exported(a, b) {
	return a || b;
}

export default function exportedDefault(a, b) {
	return a ?? b;
}

export const arrow = async (a, b) => (await a) || b;

function* generator(a, b) {
	yield a || b;
}

async function* asyncGenerator(a, b) {
	yield a || b;
}
