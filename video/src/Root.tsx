import { Composition } from "remotion";
import { Marketing } from "./Marketing";

export const RemotionRoot: React.FC = () => {
  return (
    <Composition
      id="Marketing"
      component={Marketing}
      durationInFrames={300}
      fps={30}
      width={1920}
      height={1080}
    />
  );
};
