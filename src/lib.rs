#[macro_export]
macro_rules! def_async_node {
    (
        $node_name:ident {
            state {
                $( $field:ident : $type:ty = $init:expr; )*
            }
            $(
                // ↓ ここのカッコの中を $($arg:tt)* に変更！
                fn $fn_name:ident ( $($arg:tt)* ) $body:block
            )*
        }
    ) => {
        pub struct $node_name {
            $( pub $field: $type, )*
        }

        impl $node_name {
            pub fn new() -> Self {
                Self {
                    $( $field: $init, )*
                }
            }

            $(
                // ↓ ここも $($arg:tt)* に変更！（&mut self を消す）
                pub async fn $fn_name( $($arg)* ) $body
            )*
        }
    };
}
