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


#[test]
fn boolean_test(){
    let is_absen: bool = true;
    
    println!("Endros hadir ? {}", is_absen)
}


// Untuk Char hanya 1 karakter saja, dan harus menggunakan tanda petik tunggal ''
#[test]
fn char_type(){
    let char1: char = 'a';
    let char2: char = 'b';

    println!("{} {}", char1,char2);
}

// Tipe data tuple
#[test]

fn tipe_data_tuple(){
    // imutable tuple tidak bisa di ubah data tersebut statik
    // let data: (i32,f64, bool) = (10, 10.5, true);

    let mut data:(i32,f64,bool) = (10, 10.5, true);
    println!("{:?}", data);

    // mengakses tuple dengan index mulai dari index ke 0
    // let a = data.0;
    // let b = data.1;
    // let c = data.2;


    // Descructuring tuple
    let (a,b,c) = data;
    println!("{} {} {}", a,b,c);


    data.0 = 20;
    data.1 = 20.5;
    data.2 = false;
    println!("{:?}", data);
}


fn unit(){
    println!("Unit type adalah tipe data yang tidak memiliki nilai");
}


#[test]
fn test_unit(){
    let result:() = unit();
    println!("{:?}", result);
}


#[test]
fn test_array(){
    let mut data: [i32;5] = [1,2,3,4,5];
    println!("{:?}", data);


    // mengakses array dengan index
    let a = data[0];
    println!("{} array ke index 0 ", a);

    // merubah nilai array index ke 0
    let b = data[0] = 10;
    
    println!("{:?}", b);

    // iterasi dengan for loop
    for i in 0..data.len(){
        println!("{} array ke index {} ", data[i], i);
    }


    // panjang sebuah array
    let test = data.len();

    println!("{} Panjang total data array", test);
}


#[test]
fn array_dua_dimensi(){
    let matrix: [[i32;2]; 2] = [
        [1,2],
        [3,4]
    ];

    println!("{:?}" ,matrix);
}