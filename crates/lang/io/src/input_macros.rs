/// proconio 風の宣言形式と、`input!(usize)` の式形式。
#[macro_export]
macro_rules! input {
    (from : $($body:tt)+) => { $crate::input!(@start [] from : $($body)+) };
    (from :: $($body:tt)+) => { $crate::input!(@start [] from :: $($body)+) };
    (from $provider:expr, $($body:tt)*) => { $crate::input!(@start [$provider] $($body)*) };
    (@start [$($provider:tt)*]) => {};
    (@start [$($provider:tt)*] $($body:tt)+) => {
        $crate::input!(@classify [$($provider)*] [$($body)+] [] $($body)+)
    };
    // Rust の型パスにある :: と、宣言のパターンを区切る : を区別する。
    (@classify $provider:tt $body:tt [$($pattern:tt)*] :: $($rest:tt)*) => {
        $crate::input!(@classify $provider $body [$($pattern)* ::] $($rest)*)
    };
    (@classify $provider:tt $body:tt [$($pattern:tt)+] : $($rest:tt)*) => {
        $crate::input!(@declarations $provider [$($pattern)+] $($rest)*)
    };
    (@classify $provider:tt $body:tt [] with : $($rest:tt)*) => {
        $crate::input!(@declarations $provider [with] $($rest)*)
    };
    (@classify $provider:tt $body:tt [] with $reader:expr $(,)?) => {
        $crate::input!(@expression $provider $body)
    };
    (@classify $provider:tt $body:tt [$($pattern:tt)*] $next:tt $($rest:tt)*) => {
        $crate::input!(@classify $provider $body [$($pattern)* $next] $($rest)*)
    };
    (@classify $provider:tt $body:tt $pattern:tt) => {
        $crate::input!(@expression $provider $body)
    };
    (@source $handle:ident $source:ident []) => {
        let mut $source = $crate::INPUT.lock();
    };
    (@source $handle:ident $source:ident [$provider:expr]) => {
        let mut $handle = $provider;
        let mut $source = $crate::InputSource::lock_source(&mut $handle);
    };
    (@declarations $provider:tt $pattern:tt $($rest:tt)*) => {
        $crate::input!(@source __cplib_input __cplib_source $provider);
        $crate::input!(@binding __cplib_source $pattern $($rest)* ,);
    };
    (@expression $provider:tt [$($kind:tt)*]) => {{
        $crate::input!(@source __cplib_input __cplib_source $provider);
        $crate::input!(@value __cplib_source $($kind)*)
    }};
    (@binding $source:ident [$($pattern:tt)+] [$($kind:tt)*], $($rest:tt)*) => {
        let $($pattern)+ = $crate::input!(@array $source [] $($kind)*);
        $crate::input!(@next_binding $source [] $($rest)*);
    };
    (@binding $source:ident [$($pattern:tt)+] ($($kind:tt)*), $($rest:tt)*) => {
        let $($pattern)+ = $crate::input!(@tuple $source [] $($kind)* ,);
        $crate::input!(@next_binding $source [] $($rest)*);
    };
    (@binding $source:ident [$($pattern:tt)+] with $reader:expr, $($rest:tt)*) => {
        let $($pattern)+ = $crate::RuntimeReadable::read($reader, &mut $source);
        $crate::input!(@next_binding $source [] $($rest)*);
    };
    (@binding $source:ident [$($pattern:tt)+] $ty:ty, $($rest:tt)*) => {
        let $($pattern)+ = <$ty as $crate::Readable>::read(&mut $source);
        $crate::input!(@next_binding $source [] $($rest)*);
    };
    (@next_binding $source:ident [] $(,)?) => { ::std::mem::drop($source); };
    (@next_binding $source:ident [$($pattern:tt)*] :: $($rest:tt)*) => {
        $crate::input!(@next_binding $source [$($pattern)* ::] $($rest)*);
    };
    (@next_binding $source:ident [$($pattern:tt)+] : $($rest:tt)*) => {
        $crate::input!(@binding $source [$($pattern)+] $($rest)*);
    };
    (@next_binding $source:ident [$($pattern:tt)*] $next:tt $($rest:tt)*) => {
        $crate::input!(@next_binding $source [$($pattern)* $next] $($rest)*);
    };
    (@value $source:ident [$($kind:tt)*] $(,)?) => {
        $crate::input!(@array $source [] $($kind)*)
    };
    (@value $source:ident ($($kind:tt)*) $(,)?) => {
        $crate::input!(@tuple $source [] $($kind)* ,)
    };
    (@value $source:ident with $reader:expr $(,)?) => {
        $crate::RuntimeReadable::read($reader, &mut $source)
    };
    (@value $source:ident $ty:ty $(,)?) => {
        <$ty as $crate::Readable>::read(&mut $source)
    };
    (@array $source:ident [$($kind:tt)+] ; $length:expr) => {
        $crate::input!(@repeat $source [$($kind)+] $length)
    };
    (@array $source:ident [$($kind:tt)+]) => {
        $crate::input!(@repeat $source [$($kind)+] <usize as $crate::Readable>::read(&mut $source))
    };
    (@array $source:ident [$($kind:tt)*] $next:tt $($rest:tt)*) => {
        $crate::input!(@array $source [$($kind)* $next] $($rest)*)
    };
    (@repeat $source:ident [$($kind:tt)+] $length:expr) => {{
        let __cplib_length: usize = $length;
        (0..__cplib_length)
            .map(|_| $crate::input!(@value $source $($kind)+))
            .collect::<::std::vec::Vec<_>>()
    }};
    (@tuple $source:ident [$($values:expr,)*] $(,)?) => { ($($values,)*) };
    (@tuple $source:ident [$($values:expr,)*] [$($kind:tt)*], $($rest:tt)*) => {
        $crate::input!(@tuple $source [$($values,)* $crate::input!(@array $source [] $($kind)*),] $($rest)*)
    };
    (@tuple $source:ident [$($values:expr,)*] ($($kind:tt)*), $($rest:tt)*) => {
        $crate::input!(@tuple $source [$($values,)* $crate::input!(@tuple $source [] $($kind)* ,),] $($rest)*)
    };
    (@tuple $source:ident [$($values:expr,)*] with $reader:expr, $($rest:tt)*) => {
        $crate::input!(@tuple $source [$($values,)* $crate::RuntimeReadable::read($reader, &mut $source),] $($rest)*)
    };
    (@tuple $source:ident [$($values:expr,)*] $ty:ty, $($rest:tt)*) => {
        $crate::input!(@tuple $source [$($values,)* <$ty as $crate::Readable>::read(&mut $source),] $($rest)*)
    };
    (@ $($tokens:tt)*) => { ::std::compile_error!("invalid input! syntax") };
    ($($body:tt)+) => { $crate::input!(@start [] $($body)+) };
    () => {};
}

/// `input!(type)` と同じ式形式。
#[macro_export]
macro_rules! read_value {
    ($($tokens:tt)*) => { $crate::input!($($tokens)*) };
}
