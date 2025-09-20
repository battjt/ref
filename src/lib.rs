use std::sync::{Arc, Mutex};

pub fn add(left: u64, right: u64) -> u64 {
    left + right
}

struct BO<B, T> {
    origin: Arc<Mutex<B>>,
    expr: Box<dyn Fn(&mut B) -> &mut T>,
}

impl<T> BO<T, T> {
    fn new(base: T) -> Self {
        BO {
            origin: Arc::new(Mutex::new(base)),
            expr: Box::new(|x| x),
        }
    }
}

impl<B, T> BO<B, T> {
    fn exec<F>(&self, f: F)
    where
        F: Fn(&mut T),
    {
        let mut base = self.origin.lock().unwrap();
        let value = (self.expr)(&mut *base);
        f(value);
    }

    fn map<F, R>(&self, f: F) -> BO<B, R>
    where
        F: (for<'a> Fn(&'a mut T) -> &'a mut R),
    {
        let origin = self.origin.clone();
        let expr = Box::new(move |x| f((self.expr)(x)));
        let expr = Box::leak(expr);
        let expr = Box::new(expr);
        BO { origin, expr }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    struct Person {
        name: &'static str,
        address: Address,
    }
    struct Address {
        local: &'static str,
        city: City,
    }
    struct City {
        name: &'static str,
        zip: u32,
        state: State,
    }
    enum State {
        Indiana,
        Ohio,
        Others,
    }
    #[test]
    fn simple() {
        let joe = Person {
            name: "Joe",
            address: Address {
                local: "123 main",
                city: City {
                    name: "town",
                    zip: 123,
                    state: State::Indiana,
                },
            },
        };

        let bo = BO::new(joe);
        let address_ref = bo.map(|p| &mut p.address);
        let state_ref = address_ref.map(|a| &mut a.city.state);

        //        assert_eq!("123 main".to_string(), address_ref.exec(|a| a.local));
        state_ref.exec(|s| assert!(matches!(s, State::Indiana)));
    }
}
