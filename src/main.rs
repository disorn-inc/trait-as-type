trait Gear {
    fn use_gear(&self);
}

struct Sword;
struct Bow;
struct Potion;

impl Gear for Sword {
    fn use_gear(&self) {
        println!("Using sword");
    }
}

impl Gear for Bow {
    fn use_gear(&self) {
        println!("Using bow");
    }
}

impl Gear for Potion {
    fn use_gear(&self) {
        println!("Using potion");
    }
}

fn use_gear<T: Gear>(item: T) {
    item.use_gear();
}

fn use_gear_box(item: Box<dyn Gear>) {
    item.use_gear();
}

fn use_gear_dyn(item: &dyn Gear) {
    item.use_gear();
}

/// Incase not return value cut Box<dyn Gear> for performance use &
fn use_gear_impl(item: &impl Gear) {
    item.use_gear();
}

fn main() {
    let sword = Sword;
    let bow = Bow;
    let potion = Potion;

    use_gear(sword);
    use_gear(bow);
    use_gear(potion);
    
    let sword_box = Box::new(Sword);
    let bow_box = Box::new(Bow);
    let potion_box = Box::new(Potion);

    use_gear_box(sword_box);
    use_gear_box(bow_box);
    use_gear_box(potion_box);

    let sword_dyn = &Sword;
    let bow_dyn = &Bow;
    let potion_dyn = &Potion;

    use_gear_dyn(sword_dyn);
    use_gear_dyn(bow_dyn);
    use_gear_dyn(potion_dyn);
    
    let sword_impl = Sword;
    let bow_impl = Bow;
    let potion_impl = Potion;

    use_gear_impl(&sword_impl);
    use_gear_impl(&bow_impl);
    use_gear_impl(&potion_impl);
}
