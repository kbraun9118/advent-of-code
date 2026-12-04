// use aoc_2025::Error;
// use z3::{Config, Context, Solver, ast::Int};
//
// fn main() -> Result<(), Error> {
//     let cfg = Config::new();
//     let ctx = Context::new(cfg);
//     Ok(())
// }

use z3::{Config, Context, Optimize, ast::Int};

fn main() {
    let cfg = Config::new();
    let ctx = Context::new(&cfg);
    let opt = Optimize::new(&ctx);

    let x = Int::new_const(&ctx, "x");
    opt.assert(&x.ge(&Int::from_i64(&ctx, 3)));
    let _h = opt.minimize(&x);

    assert!(opt.check().is_sat());
    let m = opt.get_model().unwrap();
    println!("x_min = {}", m.eval(&x, true).unwrap().as_i64().unwrap());
}
