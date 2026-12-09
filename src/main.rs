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

#[test]
fn test_array_dua_dimensi(){
    let data: [[i32; 2];2] = [
        [2,3],
        [4,5]
    ];
    println!("{:?}", data);
    println!("---------------------");

    // akses array dua dimensi dengan index
    println!("{:?}", data[0]);

}


const MAXIMUM : i32 = 1000;
// CONSTANTA
#[test]
fn test_constant(){
    const MINIMUM : i32 = 100;
    println!("Nilai minimum adalah maximum {}", MINIMUM);
    println!("Nilai minimum adalah maximum {}", MAXIMUM);
}

// VARIABLE SCOPE
#[test]
fn test_variable_scope(){
    println!("{}", MAXIMUM );

    let endros = 1;
    {
        println!("{}", endros);
        let armstrong = 2;
        println!("{}",armstrong);        
    }


    // println!(" {}", kurniawan); error
}


// STACK AND HEAP


#[test]
fn stack_heap(){
    function_a();
    function_b();
}

fn function_a(){

    let a = 10;
    let b = String::from("Endros");


    println!("{} {}", a,b);

}

fn function_b(){
    let a = 10;
    let b = String::from("Armstrong");

    println!("{} {}", a,b);

}


// STRING TYPE &STR & String


#[test]
fn string_type(){
    let name: &str = " Endros New Armstrong";
    let trim: &str = name.trim();

    println!("{} not using trim", name);

    println!("{} with trim", trim);
}


#[test]

fn string_type_string(){
    let mut name: String = String::from("Endros Armstrong");
    name.push_str(" New");
    println!("{}", name);
}


// REFERENCE BOROWING
// gunakan tanda & (&value)


fn full_name(first_name: &String, last_name: &String) -> String{
    format!("{} {}", first_name, last_name)
}
#[test]
fn test_full_name(){
    let first_name = String::from("Endros");
    let last_name = String::from("New");


    let name = full_name(&first_name,&last_name);

    println!("{}", name);
    println!("{}", first_name);
    println!("{}", last_name)
}



fn change_value(value: &mut String){
    value.push_str("Test");
}

#[test]
fn test_change_value(){
    let mut value = String::from("Endros");
    change_value(&mut value);
    println!(" {} ", value);
}



// Ownership
// setiap variable harus memmpunyai owner nya 

#[test]
fn ownership_rules(){
    let a = 10;

    {
        let b = 10;
        println!("{}", b);
    }

    println!("{}", a);
}

// Ownership movement
#[test]
fn ownership_movement(){
    let name1 = String::from("Endros Armstrong");


    // ownership dari name1 di pindahkan ke name2
    let name2 = name1;


    println!("{}", name2);
}

// DATA COPY
#[test]
fn data_copy(){
    let a = 10;
    // let mut b = a;

    // b = 20;

    // println!("{} {}", a,b);
    println!("{}", a);

}




#[test]
fn data_clone(){
    let name1 = String::from("Endros");
    let name2 = name1.clone();

    println!("{} {}",name1,name2);
}

#[test]
fn if_expression_test(){
    let value = 9;
    
    if value  >= 8{
        println!("Good");
    }else{
        println!("Not Good");
    }


    
}

// SLICE (RANGE)
#[test]
fn slice_reference(){
    let array : [i32;10] = [1,2,3,4,5,6,7,8,9,10];

    let slice1:&[i32] = &array[..];
    println!("{:?}", slice1);
    


    let slice2:&[i32] = &array[0..5];
    println!("{:?}", slice2);


    let slice3:&[i32] = &array[5..];
    println!("{:?}", slice3);

}



