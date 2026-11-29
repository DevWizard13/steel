use std::collections::HashMap;

use libsteel::*;
use ron::*;
use untwine::{self, parser, parser_repl};

fn main() {
    println!("{:?}", parser_repl(program));
}

parser! {
    pub program: decs=dec$ignore+ -> Ast { Ast::new(decs) }

    pub dec: ident=id ws "=" ws value=val -> Dec { Dec {id: ident.to_string(), val: value} }
    id=<('a'-'z' | 'A'-'Z' | "_") ('a'-'z' | 'A'-'Z' | '0'-'9' | "_")*> -> &str;
    val=(flt | int | str_val | cha | boo | lst | tup | map) -> Val;

    str_val: lit=str_lit -> Val { Val::Str(lit) }
    int: nums=<num+> -> Val { Val::Int(nums.parse::<i64>().expect("Can't parse numbers"))}
    flt: decimal=<num+ "." num*> ->
        Val { Val::Flt(decimal.parse::<f64>().expect("Faliled to parse flt"))}
    cha: "'" c=str_char "'" -> Val { Val::Cha(c) }
    boo = match { "fal" => Val::Boo(false),"tru" => Val::Boo(true),} -> Val;
    lst: "lst(" vals=val$lst_sep* lst_sep? ")" -> Val { Val::Lst(vals) }
    tup: "tup(" vals=val$lst_sep* lst_sep? ")" -> Val { Val::Tup(vals) }
    map: "map(" vals=kvp$lst_sep* lst_sep? ")" -> Val { Val::Map(HashMap::from_iter(vals)) }
    typ = match {
        "int" => Type::Int,
        "str" => Type::Str,
        "flt" => Type::Flt,
        "cha" => Type::Cha,
        "boo" => Type::Boo,
    } -> Type;

    kvp: k=str_lit ":" #[" \n"]* p=val -> (String, Val) {(k, p)}
    str_lit: "\"" chars=<str_char*> "\"" -> String {chars.to_string()}
    complex_typ: outer=<id+> "[" inner = typ$","+ "]" -> Type {
        match outer {
            "lst" => Type::Lst(Box::new(inner[0].clone())),
            "tup" => Type::Tup(inner),
            "map" => Type::Map(Box::new(inner[0].clone()), Box::new(inner[1].clone())),
            "sys" => Type::Sys(Box::new(inner[0].clone()), Box::new(inner[1].clone())),
            other => Type::Custom(other.to_string(), inner)
         }
    }
    str_char=("\\" escape | [^"\"\\"]) -> char;
    escape = match {
        "n" => '\n',
        "t" => '\t',
        "r" => '\r',
        "u" code=<#[repeat(4)] {|c| c.is_digit(16)}> => {
              char::from_u32(u32::from_str_radix(code, 16)
                  .expect("Not binary"))
                  .expect("Binary parsing failed")
        },
        c=[^"u"] => c,
    } -> char;
    num = <'0'-'9'> -> &str;

    lst_sep = ws* "," ws*;
    ignore = (ws | comment)*;
    ws = #["\t\r\n "];
    comment = '#' #[^"\n"]*;
}
