# Crate Documentation

**Version:** 0.16.0

**Format Version:** 56

# Module `cpal`

# How to use cpal

Here are some concepts cpal exposes:

- A [`Host`] provides access to the available audio devices on the system.
  Some platforms have more than one host available, but every platform supported by CPAL has at
  least one [default_host] that is guaranteed to be available.
- A [`Device`] is an audio device that may have any number of input and
  output streams.
- A [`Stream`] is an open flow of audio data. Input streams allow you to
  receive audio data, output streams allow you to play audio data. You must choose which
  [Device] will run your stream before you can create one. Often, a default device can be
  retrieved via the [Host].

The first step is to initialise the [`Host`]:

```
use cpal::traits::HostTrait;
let host = cpal::default_host();
```

Then choose an available [`Device`]. The easiest way is to use the default input or output
`Device` via the [`default_input_device()`] or [`default_output_device()`] methods on `host`.

Alternatively, you can enumerate all the available devices with the [`devices()`] method.
Beware that the `default_*_device()` functions return an `Option<Device>` in case no device
is available for that stream type on the system.

```no_run
# use cpal::traits::HostTrait;
# let host = cpal::default_host();
let device = host.default_output_device().expect("no output device available");
```

Before we can create a stream, we must decide what the configuration of the audio stream is
going to be.
You can query all the supported configurations with the
[`supported_input_configs()`] and [`supported_output_configs()`] methods.
These produce a list of [`SupportedStreamConfigRange`] structs which can later be turned into
actual [`SupportedStreamConfig`] structs.

If you don't want to query the list of configs,
you can also build your own [`StreamConfig`] manually, but doing so could lead to an error when
building the stream if the config is not supported by the device.

> **Note**: the `supported_input/output_configs()` methods
> could return an error for example if the device has been disconnected.

```no_run
use cpal::traits::{DeviceTrait, HostTrait};
# let host = cpal::default_host();
# let device = host.default_output_device().unwrap();
let mut supported_configs_range = device.supported_output_configs()
    .expect("error while querying configs");
let supported_config = supported_configs_range.next()
    .expect("no supported config?!")
    .with_max_sample_rate();
```

Now that we have everything for the stream, we are ready to create it from our selected device:

```no_run
use cpal::Data;
use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
# let host = cpal::default_host();
# let device = host.default_output_device().unwrap();
# let config = device.default_output_config().unwrap().into();
let stream = device.build_output_stream(
    &config,
    move |data: &mut [f32], _: &cpal::OutputCallbackInfo| {
        // react to stream events and read or write stream data here.
    },
    move |err| {
        // react to errors here.
    },
    None // None=blocking, Some(Duration)=timeout
);
```

While the stream is running, the selected audio device will periodically call the data callback
that was passed to the function. The callback is passed an instance of either [`&Data` or
`&mut Data`](Data) depending on whether the stream is an input stream or output stream respectively.

> **Note**: Creating and running a stream will *not* block the thread. On modern platforms, the
> given callback is called by a dedicated, high-priority thread responsible for delivering
> audio data to the system's audio device in a timely manner. On older platforms that only
> provide a blocking API (e.g. ALSA), CPAL will create a thread in order to consistently
> provide non-blocking behaviour (currently this is a thread per stream, but this may change to
> use a single thread for all streams). *If this is an issue for your platform or design,
> please share your issue and use-case with the CPAL team on the GitHub issue tracker for
> consideration.*

In this example, we simply fill the given output buffer with silence.

```no_run
use cpal::{Data, Sample, SampleFormat, FromSample};
use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
# let host = cpal::default_host();
# let device = host.default_output_device().unwrap();
# let supported_config = device.default_output_config().unwrap();
let err_fn = |err| eprintln!("an error occurred on the output audio stream: {}", err);
let sample_format = supported_config.sample_format();
let config = supported_config.into();
let stream = match sample_format {
    SampleFormat::F32 => device.build_output_stream(&config, write_silence::<f32>, err_fn, None),
    SampleFormat::I16 => device.build_output_stream(&config, write_silence::<i16>, err_fn, None),
    SampleFormat::U16 => device.build_output_stream(&config, write_silence::<u16>, err_fn, None),
    sample_format => panic!("Unsupported sample format '{sample_format}'")
}.unwrap();

fn write_silence<T: Sample>(data: &mut [T], _: &cpal::OutputCallbackInfo) {
    for sample in data.iter_mut() {
        *sample = Sample::EQUILIBRIUM;
    }
}
```

Not all platforms automatically run the stream upon creation. To ensure the stream has started,
we can use [`Stream::play`](traits::StreamTrait::play).

```no_run
# use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
# let host = cpal::default_host();
# let device = host.default_output_device().unwrap();
# let supported_config = device.default_output_config().unwrap();
# let sample_format = supported_config.sample_format();
# let config = supported_config.into();
# let data_fn = move |_data: &mut cpal::Data, _: &cpal::OutputCallbackInfo| {};
# let err_fn = move |_err| {};
# let stream = device.build_output_stream_raw(&config, sample_format, data_fn, err_fn, None).unwrap();
stream.play().unwrap();
```

Some devices support pausing the audio stream. This can be useful for saving energy in moments
of silence.

```no_run
# use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
# let host = cpal::default_host();
# let device = host.default_output_device().unwrap();
# let supported_config = device.default_output_config().unwrap();
# let sample_format = supported_config.sample_format();
# let config = supported_config.into();
# let data_fn = move |_data: &mut cpal::Data, _: &cpal::OutputCallbackInfo| {};
# let err_fn = move |_err| {};
# let stream = device.build_output_stream_raw(&config, sample_format, data_fn, err_fn, None).unwrap();
stream.pause().unwrap();
```

[`default_input_device()`]: traits::HostTrait::default_input_device
[`default_output_device()`]: traits::HostTrait::default_output_device
[`devices()`]: traits::HostTrait::devices
[`supported_input_configs()`]: traits::DeviceTrait::supported_input_configs
[`supported_output_configs()`]: traits::DeviceTrait::supported_output_configs

## Modules

## Module `platform`

Platform-specific items.

This module also contains the implementation of the platform's dynamically dispatched [`Host`]
type and its associated [`Device`], [`Stream`] and other associated types. These
types are useful in the case that users require switching between audio host APIs at runtime.

```rust
pub mod platform { /* ... */ }
```

### Re-exports

#### Re-export `self::platform_impl::*`

**Attributes:**

- `Other("#[doc(inline)]")`

```rust
pub use self::platform_impl::*;
```

## Module `traits`

The suite of traits allowing CPAL to abstract over hosts, devices, event loops and stream IDs.

```rust
pub mod traits { /* ... */ }
```

### Traits

#### Trait `HostTrait`

A [`Host`] provides access to the available audio devices on the system.

Each platform may have a number of available hosts depending on the system, each with their own
pros and cons.

For example, WASAPI is the standard audio host API that ships with the Windows operating
system. However, due to historical limitations with respect to performance and flexibility,
Steinberg created the ASIO API providing better audio device support for pro audio and
low-latency applications. As a result, it is common for some devices and device capabilities to
only be available via ASIO, while others are only available via WASAPI.

Another great example is the Linux platform. While the ALSA host API is the lowest-level API
available to almost all distributions of Linux, its flexibility is limited as it requires that
each process have exclusive access to the devices with which they establish streams. PulseAudio
is another popular host API that aims to solve this issue by providing user-space mixing,
however it has its own limitations w.r.t. low-latency and high-performance audio applications.
JACK is yet another host API that is more suitable to pro-audio applications, however it is
less readily available by default in many Linux distributions and is known to be tricky to
set up.

[`Host`]: crate::Host

```rust
pub trait HostTrait {
    /* Associated items */
}
```

> This trait is not object-safe and cannot be used in dynamic trait objects.

##### Required Items

###### Associated Types

- `Devices`: The type used for enumerating available devices by the host.
- `Device`: The `Device` type yielded by the host.

###### Required Methods

- `is_available`: Whether or not the host is available on the system.
- `devices`: An iterator yielding all [`Device`](DeviceTrait)s currently available to the host on the system.
- `default_input_device`: The default input audio device on the system.
- `default_output_device`: The default output audio device on the system.

##### Provided Methods

- ```rust
  fn input_devices(self: &Self) -> Result<InputDevices<<Self as >::Devices>, DevicesError> { /* ... */ }
  ```
  An iterator yielding all `Device`s currently available to the system that support one or more

- ```rust
  fn output_devices(self: &Self) -> Result<OutputDevices<<Self as >::Devices>, DevicesError> { /* ... */ }
  ```
  An iterator yielding all `Device`s currently available to the system that support one or more

##### Implementations

This trait is implemented for the following types:

- `Host`
- `Host`

#### Trait `DeviceTrait`

A device that is capable of audio input and/or output.

Please note that `Device`s may become invalid if they get disconnected. Therefore, all the
methods that involve a device return a `Result` allowing the user to handle this case.

```rust
pub trait DeviceTrait {
    /* Associated items */
}
```

> This trait is not object-safe and cannot be used in dynamic trait objects.

##### Required Items

###### Associated Types

- `SupportedInputConfigs`: The iterator type yielding supported input stream formats.
- `SupportedOutputConfigs`: The iterator type yielding supported output stream formats.
- `Stream`: The stream type created by [`build_input_stream_raw`] and [`build_output_stream_raw`].

###### Required Methods

- `name`: The human-readable name of the device.
- `supported_input_configs`: An iterator yielding formats that are supported by the backend.
- `supported_output_configs`: An iterator yielding output stream formats that are supported by the device.
- `default_input_config`: The default input stream format for the device.
- `default_output_config`: The default output stream format for the device.
- `build_input_stream_raw`: Create a dynamically typed input stream.
- `build_output_stream_raw`: Create a dynamically typed output stream.

##### Provided Methods

- ```rust
  fn supports_input(self: &Self) -> bool { /* ... */ }
  ```
  True if the device supports audio input, otherwise false

- ```rust
  fn supports_output(self: &Self) -> bool { /* ... */ }
  ```
  True if the device supports audio output, otherwise false

- ```rust
  fn build_input_stream<T, D, E>(self: &Self, config: &StreamConfig, data_callback: D, error_callback: E, timeout: Option<Duration>) -> Result<<Self as >::Stream, BuildStreamError>
where
    T: SizedSample,
    D: FnMut(&[T], &InputCallbackInfo) + Send + ''static,
    E: FnMut(StreamError) + Send + ''static { /* ... */ }
  ```
  Create an input stream.

- ```rust
  fn build_output_stream<T, D, E>(self: &Self, config: &StreamConfig, data_callback: D, error_callback: E, timeout: Option<Duration>) -> Result<<Self as >::Stream, BuildStreamError>
where
    T: SizedSample,
    D: FnMut(&mut [T], &OutputCallbackInfo) + Send + ''static,
    E: FnMut(StreamError) + Send + ''static { /* ... */ }
  ```
  Create an output stream.

##### Implementations

This trait is implemented for the following types:

- `Device`
- `Device`

#### Trait `StreamTrait`

A stream created from [`Device`](DeviceTrait), with methods to control playback.

```rust
pub trait StreamTrait {
    /* Associated items */
}
```

##### Required Items

###### Required Methods

- `play`: Run the stream.
- `pause`: Some devices support pausing the audio stream. This can be useful for saving energy in

##### Implementations

This trait is implemented for the following types:

- `Stream`
- `Stream`

## Types

### Type Alias `InputDevices`

A host's device iterator yielding only *input* devices.

```rust
pub type InputDevices<I> = std::iter::Filter<I, fn(&<I as Iterator>::Item) -> bool>;
```

### Type Alias `OutputDevices`

A host's device iterator yielding only *output* devices.

```rust
pub type OutputDevices<I> = std::iter::Filter<I, fn(&<I as Iterator>::Item) -> bool>;
```

### Type Alias `ChannelCount`

Number of channels.

```rust
pub type ChannelCount = u16;
```

### Struct `SampleRate`

**Attributes:**

- `Other("#[<cfg_attr>(target_os = \"emscripten\", wasm_bindgen)]")`

The number of samples processed per second for a single channel of audio.

```rust
pub struct SampleRate(pub u32);
```

#### Fields

| Index | Type | Documentation |
|-------|------|---------------|
| 0 | `u32` |  |

#### Implementations

##### Trait Implementations

- **Any**
  - ```rust
    fn type_id(self: &Self) -> TypeId { /* ... */ }
    ```

- **Borrow**
  - ```rust
    fn borrow(self: &Self) -> &T { /* ... */ }
    ```

- **BorrowMut**
  - ```rust
    fn borrow_mut(self: &mut Self) -> &mut T { /* ... */ }
    ```

- **Clone**
  - ```rust
    fn clone(self: &Self) -> SampleRate { /* ... */ }
    ```

- **CloneToUninit**
  - ```rust
    unsafe fn clone_to_uninit(self: &Self, dest: *mut u8) { /* ... */ }
    ```

- **Copy**
- **Debug**
  - ```rust
    fn fmt(self: &Self, f: &mut $crate::fmt::Formatter<''_>) -> $crate::fmt::Result { /* ... */ }
    ```

- **Div**
  - ```rust
    fn div(self: Self, rhs: T) -> Self { /* ... */ }
    ```

- **Duplex**
- **Eq**
- **Freeze**
- **From**
  - ```rust
    fn from(t: T) -> T { /* ... */ }
    ```
    Returns the argument unchanged.

- **FromSample**
  - ```rust
    fn from_sample_(s: S) -> S { /* ... */ }
    ```

- **Into**
  - ```rust
    fn into(self: Self) -> U { /* ... */ }
    ```
    Calls `U::from(self)`.

- **Mul**
  - ```rust
    fn mul(self: Self, rhs: T) -> Self { /* ... */ }
    ```

- **Ord**
  - ```rust
    fn cmp(self: &Self, other: &SampleRate) -> $crate::cmp::Ordering { /* ... */ }
    ```

- **PartialEq**
  - ```rust
    fn eq(self: &Self, other: &SampleRate) -> bool { /* ... */ }
    ```

- **PartialOrd**
  - ```rust
    fn partial_cmp(self: &Self, other: &SampleRate) -> $crate::option::Option<$crate::cmp::Ordering> { /* ... */ }
    ```

- **RefUnwindSafe**
- **Send**
- **StructuralPartialEq**
- **Sync**
- **ToOwned**
  - ```rust
    fn to_owned(self: &Self) -> T { /* ... */ }
    ```

  - ```rust
    fn clone_into(self: &Self, target: &mut T) { /* ... */ }
    ```

- **ToSample**
  - ```rust
    fn to_sample_(self: Self) -> U { /* ... */ }
    ```

- **TryFrom**
  - ```rust
    fn try_from(value: U) -> Result<T, <T as TryFrom<U>>::Error> { /* ... */ }
    ```

- **TryInto**
  - ```rust
    fn try_into(self: Self) -> Result<U, <U as TryFrom<T>>::Error> { /* ... */ }
    ```

- **Unpin**
- **UnwindSafe**
### Type Alias `FrameCount`

The desired number of frames for the hardware buffer.

```rust
pub type FrameCount = u32;
```

### Enum `BufferSize`

The buffer size used by the device.

[`Default`] is used when no specific buffer size is set and uses the default
behavior of the given host. Note, the default buffer size may be surprisingly
large, leading to latency issues. If low latency is desired, [`Fixed(FrameCount)`]
should be used in accordance with the [`SupportedBufferSize`] range produced by
the [`SupportedStreamConfig`] API.

[`Default`]: BufferSize::Default
[`Fixed(FrameCount)`]: BufferSize::Fixed
[`SupportedStreamConfig`]: SupportedStreamConfig::buffer_size

```rust
pub enum BufferSize {
    Default,
    Fixed(FrameCount),
}
```

#### Variants

##### `Default`

##### `Fixed`

Fields:

| Index | Type | Documentation |
|-------|------|---------------|
| 0 | `FrameCount` |  |

#### Implementations

##### Trait Implementations

- **Any**
  - ```rust
    fn type_id(self: &Self) -> TypeId { /* ... */ }
    ```

- **Borrow**
  - ```rust
    fn borrow(self: &Self) -> &T { /* ... */ }
    ```

- **BorrowMut**
  - ```rust
    fn borrow_mut(self: &mut Self) -> &mut T { /* ... */ }
    ```

- **Clone**
  - ```rust
    fn clone(self: &Self) -> BufferSize { /* ... */ }
    ```

- **CloneToUninit**
  - ```rust
    unsafe fn clone_to_uninit(self: &Self, dest: *mut u8) { /* ... */ }
    ```

- **Copy**
- **Debug**
  - ```rust
    fn fmt(self: &Self, f: &mut $crate::fmt::Formatter<''_>) -> $crate::fmt::Result { /* ... */ }
    ```

- **Duplex**
- **Eq**
- **Freeze**
- **From**
  - ```rust
    fn from(t: T) -> T { /* ... */ }
    ```
    Returns the argument unchanged.

- **FromSample**
  - ```rust
    fn from_sample_(s: S) -> S { /* ... */ }
    ```

- **Into**
  - ```rust
    fn into(self: Self) -> U { /* ... */ }
    ```
    Calls `U::from(self)`.

- **PartialEq**
  - ```rust
    fn eq(self: &Self, other: &BufferSize) -> bool { /* ... */ }
    ```

- **RefUnwindSafe**
- **Send**
- **StructuralPartialEq**
- **Sync**
- **ToOwned**
  - ```rust
    fn to_owned(self: &Self) -> T { /* ... */ }
    ```

  - ```rust
    fn clone_into(self: &Self, target: &mut T) { /* ... */ }
    ```

- **ToSample**
  - ```rust
    fn to_sample_(self: Self) -> U { /* ... */ }
    ```

- **TryFrom**
  - ```rust
    fn try_from(value: U) -> Result<T, <T as TryFrom<U>>::Error> { /* ... */ }
    ```

- **TryInto**
  - ```rust
    fn try_into(self: Self) -> Result<U, <U as TryFrom<T>>::Error> { /* ... */ }
    ```

- **Unpin**
- **UnwindSafe**
### Struct `StreamConfig`

**Attributes:**

- `Other("#[<cfg_attr>(target_os = \"emscripten\", wasm_bindgen)]")`

The set of parameters used to describe how to open a stream.

The sample format is omitted in favour of using a sample type.

```rust
pub struct StreamConfig {
    pub channels: ChannelCount,
    pub sample_rate: SampleRate,
    pub buffer_size: BufferSize,
}
```

#### Fields

| Name | Type | Documentation |
|------|------|---------------|
| `channels` | `ChannelCount` |  |
| `sample_rate` | `SampleRate` |  |
| `buffer_size` | `BufferSize` |  |

#### Implementations

##### Trait Implementations

- **Any**
  - ```rust
    fn type_id(self: &Self) -> TypeId { /* ... */ }
    ```

- **Borrow**
  - ```rust
    fn borrow(self: &Self) -> &T { /* ... */ }
    ```

- **BorrowMut**
  - ```rust
    fn borrow_mut(self: &mut Self) -> &mut T { /* ... */ }
    ```

- **Clone**
  - ```rust
    fn clone(self: &Self) -> StreamConfig { /* ... */ }
    ```

- **CloneToUninit**
  - ```rust
    unsafe fn clone_to_uninit(self: &Self, dest: *mut u8) { /* ... */ }
    ```

- **Debug**
  - ```rust
    fn fmt(self: &Self, f: &mut $crate::fmt::Formatter<''_>) -> $crate::fmt::Result { /* ... */ }
    ```

- **Duplex**
- **Eq**
- **Freeze**
- **From**
  - ```rust
    fn from(t: T) -> T { /* ... */ }
    ```
    Returns the argument unchanged.

  - ```rust
    fn from(conf: SupportedStreamConfig) -> Self { /* ... */ }
    ```

- **FromSample**
  - ```rust
    fn from_sample_(s: S) -> S { /* ... */ }
    ```

- **Into**
  - ```rust
    fn into(self: Self) -> U { /* ... */ }
    ```
    Calls `U::from(self)`.

- **PartialEq**
  - ```rust
    fn eq(self: &Self, other: &StreamConfig) -> bool { /* ... */ }
    ```

- **RefUnwindSafe**
- **Send**
- **StructuralPartialEq**
- **Sync**
- **ToOwned**
  - ```rust
    fn to_owned(self: &Self) -> T { /* ... */ }
    ```

  - ```rust
    fn clone_into(self: &Self, target: &mut T) { /* ... */ }
    ```

- **ToSample**
  - ```rust
    fn to_sample_(self: Self) -> U { /* ... */ }
    ```

- **TryFrom**
  - ```rust
    fn try_from(value: U) -> Result<T, <T as TryFrom<U>>::Error> { /* ... */ }
    ```

- **TryInto**
  - ```rust
    fn try_into(self: Self) -> Result<U, <U as TryFrom<T>>::Error> { /* ... */ }
    ```

- **Unpin**
- **UnwindSafe**
### Enum `SupportedBufferSize`

Describes the minimum and maximum supported buffer size for the device

```rust
pub enum SupportedBufferSize {
    Range {
        min: FrameCount,
        max: FrameCount,
    },
    Unknown,
}
```

#### Variants

##### `Range`

Fields:

| Name | Type | Documentation |
|------|------|---------------|
| `min` | `FrameCount` |  |
| `max` | `FrameCount` |  |

##### `Unknown`

In the case that the platform provides no way of getting the default
buffersize before starting a stream.

#### Implementations

##### Trait Implementations

- **Any**
  - ```rust
    fn type_id(self: &Self) -> TypeId { /* ... */ }
    ```

- **Borrow**
  - ```rust
    fn borrow(self: &Self) -> &T { /* ... */ }
    ```

- **BorrowMut**
  - ```rust
    fn borrow_mut(self: &mut Self) -> &mut T { /* ... */ }
    ```

- **Clone**
  - ```rust
    fn clone(self: &Self) -> SupportedBufferSize { /* ... */ }
    ```

- **CloneToUninit**
  - ```rust
    unsafe fn clone_to_uninit(self: &Self, dest: *mut u8) { /* ... */ }
    ```

- **Copy**
- **Debug**
  - ```rust
    fn fmt(self: &Self, f: &mut $crate::fmt::Formatter<''_>) -> $crate::fmt::Result { /* ... */ }
    ```

- **Duplex**
- **Eq**
- **Freeze**
- **From**
  - ```rust
    fn from(t: T) -> T { /* ... */ }
    ```
    Returns the argument unchanged.

- **FromSample**
  - ```rust
    fn from_sample_(s: S) -> S { /* ... */ }
    ```

- **Into**
  - ```rust
    fn into(self: Self) -> U { /* ... */ }
    ```
    Calls `U::from(self)`.

- **PartialEq**
  - ```rust
    fn eq(self: &Self, other: &SupportedBufferSize) -> bool { /* ... */ }
    ```

- **RefUnwindSafe**
- **Send**
- **StructuralPartialEq**
- **Sync**
- **ToOwned**
  - ```rust
    fn to_owned(self: &Self) -> T { /* ... */ }
    ```

  - ```rust
    fn clone_into(self: &Self, target: &mut T) { /* ... */ }
    ```

- **ToSample**
  - ```rust
    fn to_sample_(self: Self) -> U { /* ... */ }
    ```

- **TryFrom**
  - ```rust
    fn try_from(value: U) -> Result<T, <T as TryFrom<U>>::Error> { /* ... */ }
    ```

- **TryInto**
  - ```rust
    fn try_into(self: Self) -> Result<U, <U as TryFrom<T>>::Error> { /* ... */ }
    ```

- **Unpin**
- **UnwindSafe**
### Struct `SupportedStreamConfigRange`

Describes a range of supported stream configurations, retrieved via the
[`Device::supported_input/output_configs`](traits::DeviceTrait#required-methods) method.

```rust
pub struct SupportedStreamConfigRange {
    // Some fields omitted
}
```

#### Fields

| Name | Type | Documentation |
|------|------|---------------|
| *private fields* | ... | *Some fields have been omitted* |

#### Implementations

##### Methods

- ```rust
  pub fn new(channels: ChannelCount, min_sample_rate: SampleRate, max_sample_rate: SampleRate, buffer_size: SupportedBufferSize, sample_format: SampleFormat) -> Self { /* ... */ }
  ```

- ```rust
  pub fn channels(self: &Self) -> ChannelCount { /* ... */ }
  ```

- ```rust
  pub fn min_sample_rate(self: &Self) -> SampleRate { /* ... */ }
  ```

- ```rust
  pub fn max_sample_rate(self: &Self) -> SampleRate { /* ... */ }
  ```

- ```rust
  pub fn buffer_size(self: &Self) -> &SupportedBufferSize { /* ... */ }
  ```

- ```rust
  pub fn sample_format(self: &Self) -> SampleFormat { /* ... */ }
  ```

- ```rust
  pub fn with_sample_rate(self: Self, sample_rate: SampleRate) -> SupportedStreamConfig { /* ... */ }
  ```
  Retrieve a [`SupportedStreamConfig`] with the given sample rate and buffer size.

- ```rust
  pub fn try_with_sample_rate(self: Self, sample_rate: SampleRate) -> Option<SupportedStreamConfig> { /* ... */ }
  ```
  Retrieve a [`SupportedStreamConfig`] with the given sample rate and buffer size.

- ```rust
  pub fn with_max_sample_rate(self: Self) -> SupportedStreamConfig { /* ... */ }
  ```
  Turns this [`SupportedStreamConfigRange`] into a [`SupportedStreamConfig`] corresponding to the maximum samples rate.

- ```rust
  pub fn cmp_default_heuristics(self: &Self, other: &Self) -> std::cmp::Ordering { /* ... */ }
  ```
  A comparison function which compares two [`SupportedStreamConfigRange`]s in terms of their priority of

##### Trait Implementations

- **Any**
  - ```rust
    fn type_id(self: &Self) -> TypeId { /* ... */ }
    ```

- **Borrow**
  - ```rust
    fn borrow(self: &Self) -> &T { /* ... */ }
    ```

- **BorrowMut**
  - ```rust
    fn borrow_mut(self: &mut Self) -> &mut T { /* ... */ }
    ```

- **Clone**
  - ```rust
    fn clone(self: &Self) -> SupportedStreamConfigRange { /* ... */ }
    ```

- **CloneToUninit**
  - ```rust
    unsafe fn clone_to_uninit(self: &Self, dest: *mut u8) { /* ... */ }
    ```

- **Copy**
- **Debug**
  - ```rust
    fn fmt(self: &Self, f: &mut $crate::fmt::Formatter<''_>) -> $crate::fmt::Result { /* ... */ }
    ```

- **Duplex**
- **Eq**
- **Freeze**
- **From**
  - ```rust
    fn from(t: T) -> T { /* ... */ }
    ```
    Returns the argument unchanged.

- **FromSample**
  - ```rust
    fn from_sample_(s: S) -> S { /* ... */ }
    ```

- **Into**
  - ```rust
    fn into(self: Self) -> U { /* ... */ }
    ```
    Calls `U::from(self)`.

- **PartialEq**
  - ```rust
    fn eq(self: &Self, other: &SupportedStreamConfigRange) -> bool { /* ... */ }
    ```

- **RefUnwindSafe**
- **Send**
- **StructuralPartialEq**
- **Sync**
- **ToOwned**
  - ```rust
    fn to_owned(self: &Self) -> T { /* ... */ }
    ```

  - ```rust
    fn clone_into(self: &Self, target: &mut T) { /* ... */ }
    ```

- **ToSample**
  - ```rust
    fn to_sample_(self: Self) -> U { /* ... */ }
    ```

- **TryFrom**
  - ```rust
    fn try_from(value: U) -> Result<T, <T as TryFrom<U>>::Error> { /* ... */ }
    ```

- **TryInto**
  - ```rust
    fn try_into(self: Self) -> Result<U, <U as TryFrom<T>>::Error> { /* ... */ }
    ```

- **Unpin**
- **UnwindSafe**
### Struct `SupportedStreamConfig`

Describes a single supported stream configuration, retrieved via either a
[`SupportedStreamConfigRange`] instance or one of the
[`Device::default_input/output_config`](traits::DeviceTrait#required-methods) methods.

```rust
pub struct SupportedStreamConfig {
    // Some fields omitted
}
```

#### Fields

| Name | Type | Documentation |
|------|------|---------------|
| *private fields* | ... | *Some fields have been omitted* |

#### Implementations

##### Methods

- ```rust
  pub fn new(channels: ChannelCount, sample_rate: SampleRate, buffer_size: SupportedBufferSize, sample_format: SampleFormat) -> Self { /* ... */ }
  ```

- ```rust
  pub fn channels(self: &Self) -> ChannelCount { /* ... */ }
  ```

- ```rust
  pub fn sample_rate(self: &Self) -> SampleRate { /* ... */ }
  ```

- ```rust
  pub fn buffer_size(self: &Self) -> &SupportedBufferSize { /* ... */ }
  ```

- ```rust
  pub fn sample_format(self: &Self) -> SampleFormat { /* ... */ }
  ```

- ```rust
  pub fn config(self: &Self) -> StreamConfig { /* ... */ }
  ```

##### Trait Implementations

- **Any**
  - ```rust
    fn type_id(self: &Self) -> TypeId { /* ... */ }
    ```

- **Borrow**
  - ```rust
    fn borrow(self: &Self) -> &T { /* ... */ }
    ```

- **BorrowMut**
  - ```rust
    fn borrow_mut(self: &mut Self) -> &mut T { /* ... */ }
    ```

- **Clone**
  - ```rust
    fn clone(self: &Self) -> SupportedStreamConfig { /* ... */ }
    ```

- **CloneToUninit**
  - ```rust
    unsafe fn clone_to_uninit(self: &Self, dest: *mut u8) { /* ... */ }
    ```

- **Debug**
  - ```rust
    fn fmt(self: &Self, f: &mut $crate::fmt::Formatter<''_>) -> $crate::fmt::Result { /* ... */ }
    ```

- **Duplex**
- **Eq**
- **Freeze**
- **From**
  - ```rust
    fn from(t: T) -> T { /* ... */ }
    ```
    Returns the argument unchanged.

  - ```rust
    fn from(conf: SupportedStreamConfig) -> Self { /* ... */ }
    ```

- **FromSample**
  - ```rust
    fn from_sample_(s: S) -> S { /* ... */ }
    ```

- **Into**
  - ```rust
    fn into(self: Self) -> U { /* ... */ }
    ```
    Calls `U::from(self)`.

- **PartialEq**
  - ```rust
    fn eq(self: &Self, other: &SupportedStreamConfig) -> bool { /* ... */ }
    ```

- **RefUnwindSafe**
- **Send**
- **StructuralPartialEq**
- **Sync**
- **ToOwned**
  - ```rust
    fn to_owned(self: &Self) -> T { /* ... */ }
    ```

  - ```rust
    fn clone_into(self: &Self, target: &mut T) { /* ... */ }
    ```

- **ToSample**
  - ```rust
    fn to_sample_(self: Self) -> U { /* ... */ }
    ```

- **TryFrom**
  - ```rust
    fn try_from(value: U) -> Result<T, <T as TryFrom<U>>::Error> { /* ... */ }
    ```

- **TryInto**
  - ```rust
    fn try_into(self: Self) -> Result<U, <U as TryFrom<T>>::Error> { /* ... */ }
    ```

- **Unpin**
- **UnwindSafe**
### Struct `Data`

**Attributes:**

- `Other("#[<cfg_attr>(target_os = \"emscripten\", wasm_bindgen)]")`

A buffer of dynamically typed audio data, passed to raw stream callbacks.

Raw input stream callbacks receive `&Data`, while raw output stream callbacks expect `&mut
Data`.

```rust
pub struct Data {
    // Some fields omitted
}
```

#### Fields

| Name | Type | Documentation |
|------|------|---------------|
| *private fields* | ... | *Some fields have been omitted* |

#### Implementations

##### Methods

- ```rust
  pub fn sample_format(self: &Self) -> SampleFormat { /* ... */ }
  ```
  The sample format of the internal audio data.

- ```rust
  pub fn len(self: &Self) -> usize { /* ... */ }
  ```
  The full length of the buffer in samples.

- ```rust
  pub fn bytes(self: &Self) -> &[u8] { /* ... */ }
  ```
  The raw slice of memory representing the underlying audio data as a slice of bytes.

- ```rust
  pub fn bytes_mut(self: &mut Self) -> &mut [u8] { /* ... */ }
  ```
  The raw slice of memory representing the underlying audio data as a slice of bytes.

- ```rust
  pub fn as_slice<T>(self: &Self) -> Option<&[T]>
where
    T: SizedSample { /* ... */ }
  ```
  Access the data as a slice of sample type `T`.

- ```rust
  pub fn as_slice_mut<T>(self: &mut Self) -> Option<&mut [T]>
where
    T: SizedSample { /* ... */ }
  ```
  Access the data as a slice of sample type `T`.

##### Trait Implementations

- **Any**
  - ```rust
    fn type_id(self: &Self) -> TypeId { /* ... */ }
    ```

- **Borrow**
  - ```rust
    fn borrow(self: &Self) -> &T { /* ... */ }
    ```

- **BorrowMut**
  - ```rust
    fn borrow_mut(self: &mut Self) -> &mut T { /* ... */ }
    ```

- **Debug**
  - ```rust
    fn fmt(self: &Self, f: &mut $crate::fmt::Formatter<''_>) -> $crate::fmt::Result { /* ... */ }
    ```

- **Duplex**
- **Freeze**
- **From**
  - ```rust
    fn from(t: T) -> T { /* ... */ }
    ```
    Returns the argument unchanged.

- **FromSample**
  - ```rust
    fn from_sample_(s: S) -> S { /* ... */ }
    ```

- **Into**
  - ```rust
    fn into(self: Self) -> U { /* ... */ }
    ```
    Calls `U::from(self)`.

- **RefUnwindSafe**
- **Send**
- **Sync**
- **ToSample**
  - ```rust
    fn to_sample_(self: Self) -> U { /* ... */ }
    ```

- **TryFrom**
  - ```rust
    fn try_from(value: U) -> Result<T, <T as TryFrom<U>>::Error> { /* ... */ }
    ```

- **TryInto**
  - ```rust
    fn try_into(self: Self) -> Result<U, <U as TryFrom<T>>::Error> { /* ... */ }
    ```

- **Unpin**
- **UnwindSafe**
### Struct `StreamInstant`

A monotonic time instance associated with a stream, retrieved from either:

1. A timestamp provided to the stream's underlying audio data callback or
2. The same time source used to generate timestamps for a stream's underlying audio data
   callback.

`StreamInstant` represents a duration since some unspecified origin occurring either before
or equal to the moment the stream from which it was created begins.

## Host `StreamInstant` Sources

| Host | Source |
| ---- | ------ |
| alsa | `snd_pcm_status_get_htstamp` |
| coreaudio | `mach_absolute_time` |
| wasapi | `QueryPerformanceCounter` |
| asio | `timeGetTime` |
| emscripten | `AudioContext.getOutputTimestamp` |

```rust
pub struct StreamInstant {
    // Some fields omitted
}
```

#### Fields

| Name | Type | Documentation |
|------|------|---------------|
| *private fields* | ... | *Some fields have been omitted* |

#### Implementations

##### Methods

- ```rust
  pub fn duration_since(self: &Self, earlier: &Self) -> Option<Duration> { /* ... */ }
  ```
  The amount of time elapsed from another instant to this one.

- ```rust
  pub fn add(self: &Self, duration: Duration) -> Option<Self> { /* ... */ }
  ```
  Returns the instant in time after the given duration has passed.

- ```rust
  pub fn sub(self: &Self, duration: Duration) -> Option<Self> { /* ... */ }
  ```
  Returns the instant in time one `duration` ago.

- ```rust
  pub fn new(secs: i64, nanos: u32) -> Self { /* ... */ }
  ```

##### Trait Implementations

- **Any**
  - ```rust
    fn type_id(self: &Self) -> TypeId { /* ... */ }
    ```

- **Borrow**
  - ```rust
    fn borrow(self: &Self) -> &T { /* ... */ }
    ```

- **BorrowMut**
  - ```rust
    fn borrow_mut(self: &mut Self) -> &mut T { /* ... */ }
    ```

- **Clone**
  - ```rust
    fn clone(self: &Self) -> StreamInstant { /* ... */ }
    ```

- **CloneToUninit**
  - ```rust
    unsafe fn clone_to_uninit(self: &Self, dest: *mut u8) { /* ... */ }
    ```

- **Copy**
- **Debug**
  - ```rust
    fn fmt(self: &Self, f: &mut $crate::fmt::Formatter<''_>) -> $crate::fmt::Result { /* ... */ }
    ```

- **Duplex**
- **Eq**
- **Freeze**
- **From**
  - ```rust
    fn from(t: T) -> T { /* ... */ }
    ```
    Returns the argument unchanged.

- **FromSample**
  - ```rust
    fn from_sample_(s: S) -> S { /* ... */ }
    ```

- **Hash**
  - ```rust
    fn hash<__H: $crate::hash::Hasher>(self: &Self, state: &mut __H) { /* ... */ }
    ```

- **Into**
  - ```rust
    fn into(self: Self) -> U { /* ... */ }
    ```
    Calls `U::from(self)`.

- **Ord**
  - ```rust
    fn cmp(self: &Self, other: &StreamInstant) -> $crate::cmp::Ordering { /* ... */ }
    ```

- **PartialEq**
  - ```rust
    fn eq(self: &Self, other: &StreamInstant) -> bool { /* ... */ }
    ```

- **PartialOrd**
  - ```rust
    fn partial_cmp(self: &Self, other: &StreamInstant) -> $crate::option::Option<$crate::cmp::Ordering> { /* ... */ }
    ```

- **RefUnwindSafe**
- **Send**
- **StructuralPartialEq**
- **Sync**
- **ToOwned**
  - ```rust
    fn to_owned(self: &Self) -> T { /* ... */ }
    ```

  - ```rust
    fn clone_into(self: &Self, target: &mut T) { /* ... */ }
    ```

- **ToSample**
  - ```rust
    fn to_sample_(self: Self) -> U { /* ... */ }
    ```

- **TryFrom**
  - ```rust
    fn try_from(value: U) -> Result<T, <T as TryFrom<U>>::Error> { /* ... */ }
    ```

- **TryInto**
  - ```rust
    fn try_into(self: Self) -> Result<U, <U as TryFrom<T>>::Error> { /* ... */ }
    ```

- **Unpin**
- **UnwindSafe**
### Struct `InputStreamTimestamp`

A timestamp associated with a call to an input stream's data callback.

```rust
pub struct InputStreamTimestamp {
    pub callback: StreamInstant,
    pub capture: StreamInstant,
}
```

#### Fields

| Name | Type | Documentation |
|------|------|---------------|
| `callback` | `StreamInstant` | The instant the stream's data callback was invoked. |
| `capture` | `StreamInstant` | The instant that data was captured from the device.<br><br>E.g. The instant data was read from an ADC. |

#### Implementations

##### Trait Implementations

- **Any**
  - ```rust
    fn type_id(self: &Self) -> TypeId { /* ... */ }
    ```

- **Borrow**
  - ```rust
    fn borrow(self: &Self) -> &T { /* ... */ }
    ```

- **BorrowMut**
  - ```rust
    fn borrow_mut(self: &mut Self) -> &mut T { /* ... */ }
    ```

- **Clone**
  - ```rust
    fn clone(self: &Self) -> InputStreamTimestamp { /* ... */ }
    ```

- **CloneToUninit**
  - ```rust
    unsafe fn clone_to_uninit(self: &Self, dest: *mut u8) { /* ... */ }
    ```

- **Copy**
- **Debug**
  - ```rust
    fn fmt(self: &Self, f: &mut $crate::fmt::Formatter<''_>) -> $crate::fmt::Result { /* ... */ }
    ```

- **Duplex**
- **Eq**
- **Freeze**
- **From**
  - ```rust
    fn from(t: T) -> T { /* ... */ }
    ```
    Returns the argument unchanged.

- **FromSample**
  - ```rust
    fn from_sample_(s: S) -> S { /* ... */ }
    ```

- **Hash**
  - ```rust
    fn hash<__H: $crate::hash::Hasher>(self: &Self, state: &mut __H) { /* ... */ }
    ```

- **Into**
  - ```rust
    fn into(self: Self) -> U { /* ... */ }
    ```
    Calls `U::from(self)`.

- **PartialEq**
  - ```rust
    fn eq(self: &Self, other: &InputStreamTimestamp) -> bool { /* ... */ }
    ```

- **RefUnwindSafe**
- **Send**
- **StructuralPartialEq**
- **Sync**
- **ToOwned**
  - ```rust
    fn to_owned(self: &Self) -> T { /* ... */ }
    ```

  - ```rust
    fn clone_into(self: &Self, target: &mut T) { /* ... */ }
    ```

- **ToSample**
  - ```rust
    fn to_sample_(self: Self) -> U { /* ... */ }
    ```

- **TryFrom**
  - ```rust
    fn try_from(value: U) -> Result<T, <T as TryFrom<U>>::Error> { /* ... */ }
    ```

- **TryInto**
  - ```rust
    fn try_into(self: Self) -> Result<U, <U as TryFrom<T>>::Error> { /* ... */ }
    ```

- **Unpin**
- **UnwindSafe**
### Struct `OutputStreamTimestamp`

A timestamp associated with a call to an output stream's data callback.

```rust
pub struct OutputStreamTimestamp {
    pub callback: StreamInstant,
    pub playback: StreamInstant,
}
```

#### Fields

| Name | Type | Documentation |
|------|------|---------------|
| `callback` | `StreamInstant` | The instant the stream's data callback was invoked. |
| `playback` | `StreamInstant` | The predicted instant that data written will be delivered to the device for playback.<br><br>E.g. The instant data will be played by a DAC. |

#### Implementations

##### Trait Implementations

- **Any**
  - ```rust
    fn type_id(self: &Self) -> TypeId { /* ... */ }
    ```

- **Borrow**
  - ```rust
    fn borrow(self: &Self) -> &T { /* ... */ }
    ```

- **BorrowMut**
  - ```rust
    fn borrow_mut(self: &mut Self) -> &mut T { /* ... */ }
    ```

- **Clone**
  - ```rust
    fn clone(self: &Self) -> OutputStreamTimestamp { /* ... */ }
    ```

- **CloneToUninit**
  - ```rust
    unsafe fn clone_to_uninit(self: &Self, dest: *mut u8) { /* ... */ }
    ```

- **Copy**
- **Debug**
  - ```rust
    fn fmt(self: &Self, f: &mut $crate::fmt::Formatter<''_>) -> $crate::fmt::Result { /* ... */ }
    ```

- **Duplex**
- **Eq**
- **Freeze**
- **From**
  - ```rust
    fn from(t: T) -> T { /* ... */ }
    ```
    Returns the argument unchanged.

- **FromSample**
  - ```rust
    fn from_sample_(s: S) -> S { /* ... */ }
    ```

- **Hash**
  - ```rust
    fn hash<__H: $crate::hash::Hasher>(self: &Self, state: &mut __H) { /* ... */ }
    ```

- **Into**
  - ```rust
    fn into(self: Self) -> U { /* ... */ }
    ```
    Calls `U::from(self)`.

- **PartialEq**
  - ```rust
    fn eq(self: &Self, other: &OutputStreamTimestamp) -> bool { /* ... */ }
    ```

- **RefUnwindSafe**
- **Send**
- **StructuralPartialEq**
- **Sync**
- **ToOwned**
  - ```rust
    fn to_owned(self: &Self) -> T { /* ... */ }
    ```

  - ```rust
    fn clone_into(self: &Self, target: &mut T) { /* ... */ }
    ```

- **ToSample**
  - ```rust
    fn to_sample_(self: Self) -> U { /* ... */ }
    ```

- **TryFrom**
  - ```rust
    fn try_from(value: U) -> Result<T, <T as TryFrom<U>>::Error> { /* ... */ }
    ```

- **TryInto**
  - ```rust
    fn try_into(self: Self) -> Result<U, <U as TryFrom<T>>::Error> { /* ... */ }
    ```

- **Unpin**
- **UnwindSafe**
### Struct `InputCallbackInfo`

Information relevant to a single call to the user's input stream data callback.

```rust
pub struct InputCallbackInfo {
    // Some fields omitted
}
```

#### Fields

| Name | Type | Documentation |
|------|------|---------------|
| *private fields* | ... | *Some fields have been omitted* |

#### Implementations

##### Methods

- ```rust
  pub fn new(timestamp: InputStreamTimestamp) -> Self { /* ... */ }
  ```

- ```rust
  pub fn timestamp(self: &Self) -> InputStreamTimestamp { /* ... */ }
  ```
  The timestamp associated with the call to an input stream's data callback.

##### Trait Implementations

- **Any**
  - ```rust
    fn type_id(self: &Self) -> TypeId { /* ... */ }
    ```

- **Borrow**
  - ```rust
    fn borrow(self: &Self) -> &T { /* ... */ }
    ```

- **BorrowMut**
  - ```rust
    fn borrow_mut(self: &mut Self) -> &mut T { /* ... */ }
    ```

- **Clone**
  - ```rust
    fn clone(self: &Self) -> InputCallbackInfo { /* ... */ }
    ```

- **CloneToUninit**
  - ```rust
    unsafe fn clone_to_uninit(self: &Self, dest: *mut u8) { /* ... */ }
    ```

- **Debug**
  - ```rust
    fn fmt(self: &Self, f: &mut $crate::fmt::Formatter<''_>) -> $crate::fmt::Result { /* ... */ }
    ```

- **Duplex**
- **Eq**
- **Freeze**
- **From**
  - ```rust
    fn from(t: T) -> T { /* ... */ }
    ```
    Returns the argument unchanged.

- **FromSample**
  - ```rust
    fn from_sample_(s: S) -> S { /* ... */ }
    ```

- **Into**
  - ```rust
    fn into(self: Self) -> U { /* ... */ }
    ```
    Calls `U::from(self)`.

- **PartialEq**
  - ```rust
    fn eq(self: &Self, other: &InputCallbackInfo) -> bool { /* ... */ }
    ```

- **RefUnwindSafe**
- **Send**
- **StructuralPartialEq**
- **Sync**
- **ToOwned**
  - ```rust
    fn to_owned(self: &Self) -> T { /* ... */ }
    ```

  - ```rust
    fn clone_into(self: &Self, target: &mut T) { /* ... */ }
    ```

- **ToSample**
  - ```rust
    fn to_sample_(self: Self) -> U { /* ... */ }
    ```

- **TryFrom**
  - ```rust
    fn try_from(value: U) -> Result<T, <T as TryFrom<U>>::Error> { /* ... */ }
    ```

- **TryInto**
  - ```rust
    fn try_into(self: Self) -> Result<U, <U as TryFrom<T>>::Error> { /* ... */ }
    ```

- **Unpin**
- **UnwindSafe**
### Struct `OutputCallbackInfo`

**Attributes:**

- `Other("#[<cfg_attr>(target_os = \"emscripten\", wasm_bindgen)]")`

Information relevant to a single call to the user's output stream data callback.

```rust
pub struct OutputCallbackInfo {
    // Some fields omitted
}
```

#### Fields

| Name | Type | Documentation |
|------|------|---------------|
| *private fields* | ... | *Some fields have been omitted* |

#### Implementations

##### Methods

- ```rust
  pub fn new(timestamp: OutputStreamTimestamp) -> Self { /* ... */ }
  ```

- ```rust
  pub fn timestamp(self: &Self) -> OutputStreamTimestamp { /* ... */ }
  ```
  The timestamp associated with the call to an output stream's data callback.

##### Trait Implementations

- **Any**
  - ```rust
    fn type_id(self: &Self) -> TypeId { /* ... */ }
    ```

- **Borrow**
  - ```rust
    fn borrow(self: &Self) -> &T { /* ... */ }
    ```

- **BorrowMut**
  - ```rust
    fn borrow_mut(self: &mut Self) -> &mut T { /* ... */ }
    ```

- **Clone**
  - ```rust
    fn clone(self: &Self) -> OutputCallbackInfo { /* ... */ }
    ```

- **CloneToUninit**
  - ```rust
    unsafe fn clone_to_uninit(self: &Self, dest: *mut u8) { /* ... */ }
    ```

- **Debug**
  - ```rust
    fn fmt(self: &Self, f: &mut $crate::fmt::Formatter<''_>) -> $crate::fmt::Result { /* ... */ }
    ```

- **Duplex**
- **Eq**
- **Freeze**
- **From**
  - ```rust
    fn from(t: T) -> T { /* ... */ }
    ```
    Returns the argument unchanged.

- **FromSample**
  - ```rust
    fn from_sample_(s: S) -> S { /* ... */ }
    ```

- **Into**
  - ```rust
    fn into(self: Self) -> U { /* ... */ }
    ```
    Calls `U::from(self)`.

- **PartialEq**
  - ```rust
    fn eq(self: &Self, other: &OutputCallbackInfo) -> bool { /* ... */ }
    ```

- **RefUnwindSafe**
- **Send**
- **StructuralPartialEq**
- **Sync**
- **ToOwned**
  - ```rust
    fn to_owned(self: &Self) -> T { /* ... */ }
    ```

  - ```rust
    fn clone_into(self: &Self, target: &mut T) { /* ... */ }
    ```

- **ToSample**
  - ```rust
    fn to_sample_(self: Self) -> U { /* ... */ }
    ```

- **TryFrom**
  - ```rust
    fn try_from(value: U) -> Result<T, <T as TryFrom<U>>::Error> { /* ... */ }
    ```

- **TryInto**
  - ```rust
    fn try_into(self: Self) -> Result<U, <U as TryFrom<T>>::Error> { /* ... */ }
    ```

- **Unpin**
- **UnwindSafe**
## Re-exports

### Re-export `available_hosts`

```rust
pub use platform::available_hosts;
```

### Re-export `default_host`

```rust
pub use platform::default_host;
```

### Re-export `host_from_id`

```rust
pub use platform::host_from_id;
```

### Re-export `Device`

```rust
pub use platform::Device;
```

### Re-export `Devices`

```rust
pub use platform::Devices;
```

### Re-export `Host`

```rust
pub use platform::Host;
```

### Re-export `HostId`

```rust
pub use platform::HostId;
```

### Re-export `Stream`

```rust
pub use platform::Stream;
```

### Re-export `SupportedInputConfigs`

```rust
pub use platform::SupportedInputConfigs;
```

### Re-export `SupportedOutputConfigs`

```rust
pub use platform::SupportedOutputConfigs;
```

### Re-export `ALL_HOSTS`

```rust
pub use platform::ALL_HOSTS;
```

### Re-export `FromSample`

```rust
pub use samples_formats::FromSample;
```

### Re-export `Sample`

```rust
pub use samples_formats::Sample;
```

### Re-export `SampleFormat`

```rust
pub use samples_formats::SampleFormat;
```

### Re-export `SizedSample`

```rust
pub use samples_formats::SizedSample;
```

### Re-export `I24`

```rust
pub use samples_formats::I24;
```

### Re-export `I48`

```rust
pub use samples_formats::I48;
```

### Re-export `U24`

```rust
pub use samples_formats::U24;
```

### Re-export `U48`

```rust
pub use samples_formats::U48;
```

### Re-export `error::*`

```rust
pub use error::*;
```

