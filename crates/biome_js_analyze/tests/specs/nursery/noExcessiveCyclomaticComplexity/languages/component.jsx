// JSX. A conditional inside JSX is an ordinary conditional expression, and a
// logical expression used to guard an element is an ordinary logical expression.
function Component({ user, isLoading }) {
	return <div>{isLoading ? <Spinner /> : user && <Name value={user} />}</div>;
}

const Arrow = ({ items }) => (
	<ul>{items?.length && items.map((item) => <li key={item.id} />)}</ul>
);

class ClassComponent {
	render() {
		return <div>{this.props.a || this.props.b}</div>;
	}
}
