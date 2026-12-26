#[macro_export]
macro_rules! def_async_node {
    (
        $node_name:ident {
            state {
                $( $field:ident : $type:ty = $init:expr; )*
            }
              $(
                fn $fn_name:ident ( $($arg:tt)* ) $( -> $ret:ty )? $body:block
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
                
                pub async fn $fn_name( $($arg)* ) $( -> $ret )? $body
            )*
        }
    };
}
