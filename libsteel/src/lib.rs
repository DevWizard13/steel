use serde::{self, Deserialize, Serialize};
use std::collections::HashMap;

#[derive(Debug, Serialize, Deserialize, PartialEq, Clone)]
pub struct Ast(Vec<Dec>);

impl Ast {
    pub fn new(v: Vec<Dec>) -> Ast {
        Ast(v)
    }
}

#[derive(Debug, Serialize, Deserialize, PartialEq, Clone)]
pub struct Dec {
    pub id: String,
    pub val: Val,
}

#[derive(Debug, Serialize, Deserialize, PartialEq, Clone)]
pub enum Type {
    Int,
    Str,
    Flt,
    Cha,
    Boo,
    Lst(Box<Type>),
    Tup(Vec<Type>),
    Map(Box<Type>, Box<Type>),
    Sys(Box<Type>, Box<Type>),
    Typ,
    Idn,
    Var,
    Custom(String, Vec<Type>),
}

#[derive(Debug, Serialize, Deserialize, PartialEq, Clone)]
pub struct TypeErr(String);

#[derive(Debug, Serialize, Deserialize, PartialEq, Clone)]
pub enum Val {
    Int(i64),
    Str(String),
    Flt(f64),
    Cha(char),
    Boo(bool),
    Lst(Vec<Val>),
    Map(HashMap<String, Val>),
    Tup(Vec<Val>),
    Sys(Sys),
    Typ(Type),
    Idn(String),
    Var(Box<Val>),
}

#[derive(Debug, Serialize, Deserialize, PartialEq, Clone)]
pub enum HasVal {
    Val(Val),
    Acc(Acc),
}

#[derive(Debug, Serialize, Deserialize, PartialEq, Clone)]
pub struct Blk(Vec<Line>);

impl Blk {
    pub fn new(b: Vec<Line>) -> Self {
        Blk(b)
    }
}

#[derive(Debug, Serialize, Deserialize, PartialEq, Clone)]
pub struct Line(Vec<LnElem>);

impl Line {
    pub fn new(v: Vec<LnElem>) -> Self {
        Line(v)
    }
}

#[derive(Debug, Serialize, Deserialize, PartialEq, Clone)]
pub struct Sys {
    pub input: Vec<Type>,
    pub block: Blk,
    pub out: Type,
}

impl Sys {
    pub fn new(input: Vec<Type>, block: Blk, out: Type) -> Sys {
        Sys { input, block, out }
    }
}

#[derive(Debug, Serialize, Deserialize, PartialEq, Clone)]
pub enum LnElem {
    Cmd(Cmd),
    Write(Cmd),
    Par(Line),
    Blk(Blk),
}

#[derive(Debug, Serialize, Deserialize, PartialEq, Clone)]
pub struct Cmd {
    pub main: Acc,
    pub args: Vec<HasVal>,
}

#[derive(Debug, Serialize, Deserialize, PartialEq, Clone)]
pub struct Acc(String, Vec<Val>);

impl Acc {
    pub fn new(f: String, later: Vec<Val>) -> Acc {
        Acc(f, later)
    }
}
