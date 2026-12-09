export default class Widget {
  render() {
    return <div />;
  }
}

export const Label = (props: { text: string }) => <span>{props.text}</span>;
