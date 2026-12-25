use Sphynx::def_async_node;

def_async_node! {
    motor {
        state {
            speed: f32 = 0.0;
            direction: f32 = 0.0;
        }

        fn set_speed(&mut self, new_speed: f32) {
            self.speed = new_speed;
            println!("Speed set to: {}", self.speed);
        }

        fn set_direction(&mut self, new_direction: f32) {
            self.direction = new_direction;
            println!("Direction set to: {}", self.direction);
        }
    }
}
#[tokio::main]
async fn main() {
    let mut motor = motor::new();
    motor.set_speed(10.0).await;
    motor.set_direction(45.0).await;
}