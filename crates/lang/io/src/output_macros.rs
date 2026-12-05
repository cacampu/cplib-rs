/// 値を空白区切りで出力する。書式文字列も使える。
#[macro_export]
macro_rules! out {
    ($($tokens:tt)*) => { $crate::__output!(__print_args; $($tokens)*) };
}

/// `out!` と同じ形式で末尾に改行を出力する。
#[macro_export]
macro_rules! outln {
    ($($tokens:tt)*) => { $crate::__output!(__print_args_ln; $($tokens)*) };
}

#[doc(hidden)]
#[macro_export]
macro_rules! __output {
    ($write:ident;) => { $crate::$write(::std::format_args!("")) };
    ($write:ident; - $first:literal $(, $rest:expr)* $(,)?) => {
        $crate::__output!(@values $write; -$first $(, $rest)*)
    };
    ($write:ident; true $(, $rest:expr)* $(,)?) => {
        $crate::__output!(@values $write; true $(, $rest)*)
    };
    ($write:ident; false $(, $rest:expr)* $(,)?) => {
        $crate::__output!(@values $write; false $(, $rest)*)
    };
    ($write:ident; $format:literal $(, $($args:tt)*)?) => {
        $crate::$write(::std::format_args!($format $(, $($args)*)?))
    };
    ($write:ident; $first:expr $(, $rest:expr)* $(,)?) => {
        $crate::__output!(@values $write; $first $(, $rest)*)
    };
    (@values $write:ident; $first:expr $(, $rest:expr)*) => {
        $crate::$write(::std::format_args!(
            ::std::concat!("{}", $($crate::__output!(@separator $rest)),*),
            $crate::printable(&$first) $(, $crate::printable(&$rest))*
        ))
    };
    (@separator $value:expr) => { " {}" };
}

/// ローカル実行時に式と値を stderr へ出力する。書式文字列で内容も指定できる。
#[macro_export]
macro_rules! debug {
    ($($tokens:tt)*) => {{
        if $crate::__debug_enabled() {
            $crate::__debug_output!($($tokens)*);
        }
    }};
}

#[doc(hidden)]
#[macro_export]
macro_rules! __debug_output {
    () => { $crate::__debug_args(::std::format_args!("")) };
    (- $first:literal $(, $rest:expr)* $(,)?) => {
        $crate::__debug_output!(@values -$first $(, $rest)*)
    };
    (true $(, $rest:expr)* $(,)?) => {
        $crate::__debug_output!(@values true $(, $rest)*)
    };
    (false $(, $rest:expr)* $(,)?) => {
        $crate::__debug_output!(@values false $(, $rest)*)
    };
    ($format:literal $(, $($args:tt)*)?) => {
        $crate::__debug_args(::std::format_args!($format $(, $($args)*)?))
    };
    ($first:expr $(, $rest:expr)* $(,)?) => {
        $crate::__debug_output!(@values $first $(, $rest)*)
    };
    (@values $first:expr $(, $rest:expr)*) => {{
        #[allow(unused_imports)]
        use $crate::__DebugDisplay as _;
        $crate::__debug_args(::std::format_args!(
            ::std::concat!("{}: {}", $($crate::__debug_output!(@separator $rest)),*),
            ::std::stringify!($first),
            (&&&$crate::__DebugValue(&$first)).as_debug_display()
            $(, ::std::stringify!($rest), (&&&$crate::__DebugValue(&$rest)).as_debug_display())*
        ));
    }};
    (@separator $value:expr) => { ", {}: {}" };
}
