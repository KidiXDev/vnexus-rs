import { Rectangle, type BarShapeProps } from 'recharts';

export function renderColoredBar(
  props: BarShapeProps & { payload?: { fill?: string } }
) {
  return (
    <Rectangle
      x={props.x}
      y={props.y}
      width={props.width}
      height={props.height}
      radius={props.radius}
      fill={props.payload?.fill ?? props.fill}
    />
  );
}
