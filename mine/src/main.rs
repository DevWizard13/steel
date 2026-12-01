use std::collections::HashMap;

use libsteel::*;
use ron::*;
use untwine::{self, parser, parser_repl};

fn main() {
    println!("{:?}", parser_repl(sys));
}

parser! {
    pub program: decs=dec$ignore+ -> Ast { Ast::new(decs) }

    pub dec: ident=id ws "=" ws value=val -> Dec { Dec {id: ident.to_string(), val: value} }
    id=<('a'-'z' | 'A'-'Z' | "_") ('a'-'z' | 'A'-'Z' | '0'-'9' | "_")*> -> &str;
    id_val: i=id -> Val { Val::Idn(i.to_string()) }
    val=(flt | int | str_val | cha | boo | lst | tup | map | sys | typ_val | id_val) -> Val;

    has_val = (acc_hasval | val_hasval) -> HasVal;
    val_hasval: v=val -> HasVal { HasVal::Val(v) }
    acc_hasval: a=acc -> HasVal { HasVal::Acc(a) }

    str_val: lit=str_lit -> Val { Val::Str(lit) }
    int: nums=<num+> -> Val { Val::Int(nums.parse::<i64>().expect("Can't parse numbers"))}
    flt: decimal=<num+ "." num*> ->
        Val { Val::Flt(decimal.parse::<f64>().expect("Faliled to parse flt"))}
    cha: "'" c=str_char "'" -> Val { Val::Cha(c) }
    boo = match { "fal" => Val::Boo(false),"tru" => Val::Boo(true),} -> Val;
    lst: "lst(" vals=val$lst_sep* lst_sep? ")" -> Val { Val::Lst(vals) }
    tup: "tup(" vals=val$lst_sep* lst_sep? ")" -> Val { Val::Tup(vals) }
    map: "map(" vals=kvp$lst_sep* lst_sep? ")" -> Val { Val::Map(HashMap::from_iter(vals)) }
    typ_val: t=typ -> Val { Val::Typ(t) }

    pub sys: i=typ$lst_sep+ lst_sep? ws* "->" b=blk "->>" ws* o=typ -> Val { Val::Sys(Sys::new(i, b, o)) }

    pub lin: l=ln_elem$pipe+ -> Line { Line::new(l) }
    pub ln_blk: "{" b=blk "}" -> LnElem { LnElem::Blk(b) }
    pub blk: ws* b=lin$ln_sep+ ln_sep? ws* -> Blk { Blk::new(b) }
    ln_elem = (par | ln_cmd | ln_blk) -> LnElem;
    par: "-<" l=lin ">-" -> LnElem { LnElem::Par(l) }
    ln_cmd: c=cmd -> LnElem { LnElem::Cmd(c) }
    pub cmd: main=acc ws? args=has_val$ws* -> Cmd { Cmd{main, args} }
    pub acc: f=<id> ":"? l=acc_idx$":"* -> Acc { Acc::new(f.to_string(), l) }
    acc_idx = (int | str_val | id_val) -> Val;
    pipe = ws* "|" ws*;

    typ = (simple_typ | complex_typ) -> Type;
    kvp: k=str_lit ":" #[" \n"]* p=val -> (String, Val) {(k, p)}
    str_lit: "\"" chars=<str_char*> "\"" -> String {chars.to_string()}
    simple_typ = match {
            "int" => Type::Int,
            "str" => Type::Str,
            "flt" => Type::Flt,
            "cha" => Type::Cha,
            "boo" => Type::Boo,
        } -> Type;
    complex_typ: outer=<id> "[" inner = typ$","+ "]" -> Type {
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
    ln_sep = ws* ";" ws*;
    ignore = (ws | comment)*;
    ws = #["\t\r\n "];
    comment = '#' #[^"\n"]*;
}
