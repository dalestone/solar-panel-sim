# Solar Panel Simulator

A small Rust + Bevy simulation that shows how solar panel output changes with time of day, panel tilt, cloud cover, and household load.

## Features

- Animated sun movement across the sky
- Multiple visible light rays between the sun and panel
- Softer sun and cloud visuals
- Live readouts for irradiance, panel output, and net power
- Interactive controls for time, tilt, clouds, and load

## Screenshots

### Default daylight

![Default daylight](screenshots/default.png)

### Cloudy afternoon

![Cloudy afternoon](screenshots/cloudy.png)

### Late-day sunlight

![Late-day sunlight](screenshots/sunset.png)

## Run

```bash
cargo run
```

## Controls

- `A / D`: adjust time
- `Left / Right`: tilt the panel
- `Up / Down`: change house load
- `C / V`: add or remove cloud cover
- `Space`: toggle automatic time progression

## Tech

- Rust
- Bevy 0.15
