fn main() {
    println!("Hello, world!");

    println!("Hello rust, I am Endros here!");
}

#[test]
fn hello_test(){
    println!("Hello ini test rust");  
}

#[test]
fn test_variable(){
    let  name = "Endros Armstrong";
    println!("Hello, my name is {}", name);
   
   
}

#[test]
fn static_typing(){
    let name = "Hello Endros";
    println!("Hello, my name is {}", name);
//  let name = 10;
    println!("Hello, my name is {}", name);
}

#[test]
fn shadowing(){
    let name = "Endros Armstrong";
    println!("Hello my name is {}", name);

    let name = "coba";
    println!("Hello, my name is {}", name);
}

#[test]
fn comment(){
    // let name = "Endros";

    println!("Komentar ini tidak akan di eksekusi");
}

// Explicit
#[test]
fn explicit(){
    let age: i32 = 20;
    println!("{}", age);
}

#[test]

fn number_convertion(){
    let a:i8 = 10;
    println!("{}", a);

    let b:i16 = a as i16;
    println!("{}", b);

    let c:i32 = b as i32;
    println!("{}", c);

    let d:i64 = 100000000;
    println!("{}", d);
    
    
    let e: i8 = d as i8;
    println!("{}", e);

}


#[test]
fn boolean_operator(){
    let absen = 70;
    let nilai_akhir = 800;


    let lulus = absen >=75;
    let lulus_nilai_akhir = nilai_akhir >= 750;

    let lulus_final =  lulus && lulus_nilai_akhir;

    println!("{}", lulus_final);   
}
