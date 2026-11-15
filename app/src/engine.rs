use rust_decimal::{Decimal, prelude::{FromPrimitive, ToPrimitive}};
use serde::{Deserialize, Serialize};
use std::str::FromStr;
use crate::i18n::{tr, trf};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Mode { Basic, Scientific, Programmer, Financial, Units, Currency }
impl Mode {
    pub const ALL: [Self; 6] = [Self::Basic, Self::Scientific, Self::Programmer, Self::Financial, Self::Units, Self::Currency];
    pub fn label(self) -> &'static str { match self {
        Self::Basic=>"Standard", Self::Scientific=>"Scientific", Self::Programmer=>"Programmer",
        Self::Financial=>"Financial", Self::Units=>"Unit converter", Self::Currency=>"Currency",
    }}
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Angle { Degrees, Radians, Gradians }
impl Angle {
    pub fn factor(self)->f64 { match self { Self::Degrees=>std::f64::consts::PI/180.0, Self::Radians=>1.0, Self::Gradians=>std::f64::consts::PI/200.0 } }
    pub fn label(self)->&'static str {match self {Self::Degrees=>"DEG",Self::Radians=>"RAD",Self::Gradians=>"GRAD"}}
}
#[derive(Clone, Copy)]
pub struct Options {pub mode:Mode, pub angle:Angle, pub precedence:bool, pub base:u32}
impl Default for Options {fn default()->Self {Self{mode:Mode::Scientific,angle:Angle::Degrees,precedence:true,base:10}}}

#[derive(Clone, Copy, Debug)]
pub enum Number { Real(f64), Dec(Decimal), Int(i64) }
impl Number {
    pub fn real(self)->f64 {match self {Self::Real(v)=>v,Self::Dec(v)=>v.to_f64().unwrap_or(f64::NAN),Self::Int(v)=>v as f64}}
    pub fn integer(self)->Result<i64,String> {match self {Self::Int(v)=>Ok(v),_=>{let v=self.real();if v.is_finite()&&v.fract()==0.0&&v>=i64::MIN as f64&&v<(i64::MAX as f64){Ok(v as i64)}else{Err(tr("A 64-bit integer is required"))}}}}
    pub fn raw(self)->String {match self {Self::Dec(v)=>v.normalize().to_string(),Self::Int(v)=>v.to_string(),Self::Real(v)=>v.to_string()}}
    pub fn display(self,base:u32,format:u8,places:u32,trim:bool,grouping:bool)->String {
        if let Self::Int(v)=self {return match base {16=>format!("{:X}",v as u64),8=>format!("{:o}",v as u64),2=>format!("{:b}",v as u64),_=>v.to_string()}}
        let v=self.real(); if !v.is_finite(){return tr("Error")}
        let mut s=match format {
            1=>match self {Self::Dec(d)=>format!("{:.*}",places as usize,d.round_dp(places)),_=>format!("{:.*}",places as usize,v)},
            2=>format!("{:.*e}",places as usize,v),
            3=>{let exp=if v==0.0{0}else{(v.abs().log10()/3.0).floor() as i32*3};format!("{:.*}e{:+}",places as usize,v/10f64.powi(exp),exp)},
            _=>match self {Self::Dec(d)=>d.normalize().to_string(),_=>{if v!=0.0&&(v.abs()<1e-9||v.abs()>=1e15){format!("{:.12e}",v)}else{format!("{:.12}",v)}}},
        };
        if trim||format==0 {
            let (main,exp)=s.split_once('e').map(|(a,b)|(a.to_string(),Some(b.to_string()))).unwrap_or((s.clone(),None));
            let main=if main.contains('.') {main.trim_end_matches('0').trim_end_matches('.').to_string()}else{main};
            s=if let Some(e)=exp{format!("{}e{}",main,e)}else{main};
        }
        if s=="-0"{s="0".into()}
        if grouping&&!s.contains('e') {
            let (whole,tail)=s.split_once('.').map(|(a,b)|(a.to_string(),format!(",{}",b))).unwrap_or((s.clone(),String::new()));
            let mut out=String::new(); let digits=whole.trim_start_matches('-');
            for (i,ch) in digits.chars().enumerate(){if i>0&&(digits.len()-i)%3==0{out.push('\u{202f}')}out.push(ch)}
            s=format!("{}{}{}",if whole.starts_with('-'){"−"}else{""},out,tail);
        } else {s=s.replace('.',",")}
        s
    }
}
fn checked(v:f64)->Result<Number,String>{if v.is_finite(){Ok(Number::Real(v))}else{Err(tr("Result undefined or out of range"))}}
fn decimal(n:Number)->Result<Decimal,String>{match n{Number::Dec(d)=>Ok(d),Number::Int(i)=>Ok(Decimal::from(i)),Number::Real(f)=>Decimal::from_f64(f).ok_or_else(||tr("Number out of range"))}}
fn result_mode(v:f64,opt:Options)->Result<Number,String>{
    if !v.is_finite(){return Err(tr("Result undefined or out of range"))}
    if opt.mode==Mode::Programmer {if v>=i64::MIN as f64&&v<i64::MAX as f64{Ok(Number::Int(v.round_ties_even() as i64))}else{Err(tr("Number out of range"))}}
    else if opt.mode==Mode::Basic||opt.mode==Mode::Financial {Decimal::from_f64(v).map(Number::Dec).ok_or_else(||tr("Number out of range"))}
    else {Ok(Number::Real(v))}
}
fn parse_number(s:&str,opt:Options)->Result<Number,String>{
    if opt.mode==Mode::Programmer {
        let (digits,base)=if let Some(t)=s.strip_prefix("0x").or_else(||s.strip_prefix("0X")){(t,16)}else{(s,opt.base)};
        return if base==10 {s.parse::<i64>().map(Number::Int).map_err(|_|tr("Invalid integer or integer out of range"))}
        else{u64::from_str_radix(digits,base).map(|n|Number::Int(n as i64)).map_err(|_|trf!("Invalid digit in base {0}",base))}
    }
    if opt.mode==Mode::Basic||opt.mode==Mode::Financial {
        Decimal::from_str(s).or_else(|_|Decimal::from_scientific(s)).map(Number::Dec).map_err(|_|tr("Invalid decimal number"))
    }else{checked(s.parse().map_err(|_|tr("Invalid number"))?)}
}
pub fn binary(a:Number,op:&str,b:Number,opt:Options)->Result<Number,String>{
    if opt.mode==Mode::Programmer {
        let x=a.integer()?;let y=b.integer()?;
        let v=match op {
            "+"=>x.wrapping_add(y),"-"=>x.wrapping_sub(y),"*"=>x.wrapping_mul(y),
            "/"=>if y==0{return Err(tr("Division by zero"))}else{x.wrapping_div(y)},
            "mod"=>if y==0{return Err(tr("Division by zero"))}else{x.wrapping_rem(y)},
            "and"=>x&y,"or"=>x|y,"xor"=>x^y,"<<"=>shift(x,y),">>"=>shift(x,-y.clamp(-64,64)),
            "^"=>return result_mode((x as f64).powf(y as f64),opt),
            _=>return Err(tr("Invalid operation")),
        };return Ok(Number::Int(v))
    }
    if matches!(a,Number::Dec(_))&&matches!(b,Number::Dec(_)) {
        let x=decimal(a)?;let y=decimal(b)?;
        let v=match op {"+"=>x.checked_add(y),"-"=>x.checked_sub(y),"*"=>x.checked_mul(y),"/"=>x.checked_div(y),"mod"=>x.checked_rem(y),_=>None};
        if ["+","-","*","/","mod"].contains(&op){return v.map(Number::Dec).ok_or_else(||tr("Division by zero or number out of range"))}
    }
    let x=a.real();let y=b.real();let v=match op{"+"=>x+y,"-"=>x-y,"*"=>x*y,"/"=>x/y,"^"=>power(x,y),"mod"=>x%y,_=>return Err(tr("Invalid operation"))};
    if opt.mode==Mode::Basic||opt.mode==Mode::Financial{result_mode(v,opt)}else{checked(v)}
}
pub fn shift(value:i64,amount:i64)->i64 {
    let n=amount.clamp(-64,64); if n.abs()==64{return 0}
    if n>=0 {(value as u64).wrapping_shl(n as u32) as i64}else{((value as u64)>>((-n) as u32))as i64}
}
fn power(x:f64,y:f64)->f64{
    if x<0.0&&y<1.0&&(1.0/y).fract()==0.0&&(1.0/y)%2.0!=0.0 {-(-x).powf(y)}else{x.powf(y)}
}
pub fn factorial(n:f64)->f64{
    if !n.is_finite()||n<0.0{return f64::NAN}
    if n.fract()==0.0 {if n>170.0{return f64::INFINITY}return (1..=n as u32).fold(1.0,|p,x|p*x as f64)}
    gamma(n+1.0)
}
fn gamma(z:f64)->f64 {
    // Independently selected Lanczos coefficients; marked estimated in mechanics.
    let c=[676.5203681218851,-1259.1392167224028,771.3234287776531,-176.6150291621406,12.507343278686905,-0.13857109526572012,9.984369578019572e-6,1.5056327351493116e-7];
    if z<0.5{return std::f64::consts::PI/((std::f64::consts::PI*z).sin()*gamma(1.0-z))}
    let z=z-1.0;let mut x=0.9999999999998099;for(i,c)in c.iter().enumerate(){x+=c/(z+i as f64+1.0)}
    let t=z+7.5;(2.0*std::f64::consts::PI).sqrt()*t.powf(z+0.5)*(-t).exp()*x
}
fn trig_sin(x:f64,angle:Angle)->f64 {
    if angle!=Angle::Radians {
        let d=if angle==Angle::Gradians{x*0.9}else{x};
        let r=d.rem_euclid(360.0);
        if r==0.0||r==180.0{return 0.0}
        if r==30.0||r==150.0{return 0.5}
        if r==210.0||r==330.0{return -0.5}
    }
    (x*angle.factor()).sin()
}
fn trig_cos(x:f64,angle:Angle)->f64 {
    if angle!=Angle::Radians {
        let d=if angle==Angle::Gradians{x*0.9}else{x};
        let r=d.rem_euclid(360.0);
        if r==90.0||r==270.0{return 0.0}
        if r==60.0||r==300.0{return 0.5}
        if r==120.0||r==240.0{return -0.5}
    }
    (x*angle.factor()).cos()
}
pub fn function(name:&str,args:&[Number],opt:Options)->Result<Number,String>{
    if args.is_empty(){return Err(tr("Enter an argument"))}
    let x=args[0].real(); let a=opt.angle.factor();
    if opt.mode==Mode::Programmer {
        let n=args[0].integer()?;
        match name {
            "neg"=>return Ok(Number::Int(n.wrapping_neg())),
            "abs"=>return Ok(Number::Int(n.wrapping_abs())),
            "square"=>return Ok(Number::Int(n.wrapping_mul(n))),
            "cube"=>return Ok(Number::Int(n.wrapping_mul(n).wrapping_mul(n))),
            "inv"=>return if n==0{Err(tr("Division by zero"))}else{Ok(Number::Int(1/n))},
            "not"=>return Ok(Number::Int(!n)),
            "rol"=>return Ok(Number::Int((n as u64).rotate_left(1) as i64)),
            "ror"=>return Ok(Number::Int((n as u64).rotate_right(1) as i64)),
            "fact"=>{if !(0..170).contains(&n){return Err(tr("Factorial out of range"))}return Ok(Number::Int((1..=n).fold(1i64,|p,k|p.wrapping_mul(k))))},
            _=>{}
        }
    }
    if args.len()==2 {
        let y=args[1].real();
        return result_mode(match name {
            "root"=>power(x,1.0/y),"pow"=>power(x,y),"log"=>x.log(y),
            "npr"|"ncr"=>{if x.fract()!=0.0||y.fract()!=0.0||x<0.0||y<0.0||y>x{f64::NAN}else{let p=factorial(x)/factorial(x-y);if name=="ncr"{p/factorial(y)}else{p}}},
            _=>return Err(tr("This function requires one argument")),
        },opt)
    }
    if args.len()!=1{return Err(tr("Invalid number of arguments"))}
    let v=match name {
        "sin"=>trig_sin(x,opt.angle),"cos"=>trig_cos(x,opt.angle),"tan"=>trig_sin(x,opt.angle)/trig_cos(x,opt.angle),
        "asin"=>x.asin()/a,"acos"=>x.acos()/a,"atan"=>x.atan()/a,
        "sec"=>1.0/trig_cos(x,opt.angle),"csc"=>1.0/trig_sin(x,opt.angle),"cot"=>trig_cos(x,opt.angle)/trig_sin(x,opt.angle),
        "asec"=>(1.0/x).acos()/a,"acsc"=>(1.0/x).asin()/a,"acot"=>(std::f64::consts::FRAC_PI_2-x.atan())/a,
        "sinh"=>x.sinh(),"cosh"=>x.cosh(),"tanh"=>x.tanh(),"asinh"=>x.asinh(),"acosh"=>x.acosh(),"atanh"=>x.atanh(),
        "sech"=>1.0/x.cosh(),"csch"=>1.0/x.sinh(),"coth"=>1.0/x.tanh(),
        "asech"=>(1.0/x).acosh(),"acsch"=>(1.0/x).asinh(),"acoth"=>(1.0/x).atanh(),
        "sqrt"=>x.sqrt(),"cbrt"=>x.cbrt(),"square"=>x*x,"cube"=>x*x*x,"inv"=>1.0/x,
        "ln"=>x.ln(),"log"=>x.log10(),"log2"=>x.log2(),"log8"=>x.log(8.0),"log16"=>x.log(16.0),
        "exp"=>x.exp(),"pow10"=>10f64.powf(x),"pow2"=>2f64.powf(x),"pow8"=>8f64.powf(x),"pow16"=>16f64.powf(x),
        "abs"=>x.abs(),"floor"=>x.floor(),"ceil"=>x.ceil(),"frac"=>x.fract(),"neg"=>-x,
        "fact"=>factorial(x),"rad"=>x*std::f64::consts::PI/180.0,"deg"=>x*180.0/std::f64::consts::PI,
        _=>return Err(trf!("Unknown function: {0}",name)),
    };
    if matches!(name,"inv"|"square"|"cube"|"neg"|"abs") {
        if let Number::Dec(d)=args[0] {
            return match name{
                "inv"=>Decimal::ONE.checked_div(d),"square"=>d.checked_mul(d),"cube"=>d.checked_mul(d).and_then(|s|s.checked_mul(d)),
                "neg"=>Decimal::ZERO.checked_sub(d),"abs"=>Some(d.abs()),_=>None
            }.map(Number::Dec).ok_or_else(||tr("Division by zero or number out of range"))
        }
    }
    result_mode(v,opt)
}

#[derive(Clone,Debug,PartialEq)]
enum Token { Number(String), Name(String), Op(String), LParen, RParen, Sep, Percent, Fact, End }
fn lex(s:&str,opt:Options)->Result<Vec<Token>,String>{
    if s.len()>4096{return Err(tr("Expression too long"))}
    let normalized=s.replace('×',"*").replace('÷',"/").replace('−',"-").replace(',',".").replace('π',"pi").replace('\u{202f}',"");
    let c:Vec<char>=normalized.chars().collect();let mut p=0;let mut out=Vec::new();
    while p<c.len(){
        let ch=c[p];if ch.is_whitespace(){p+=1;continue}
        if ch.is_ascii_digit()||ch=='.'||(opt.mode==Mode::Programmer&&opt.base==16&&('A'..='F').contains(&ch)) {
            let start=p;p+=1;
            while p<c.len() {
                let ch=c[p];
                if ch.is_ascii_digit()||ch=='.'||(opt.mode==Mode::Programmer&&(ch.is_ascii_hexdigit()||ch=='x'||ch=='X')){p+=1}
                else if opt.mode!=Mode::Programmer&&(ch=='e'||ch=='E') {
                    p+=1;if p<c.len()&&(c[p]=='+'||c[p]=='-'){p+=1}
                    while p<c.len()&&c[p].is_ascii_digit(){p+=1}break
                }else{break}
            }
            out.push(Token::Number(c[start..p].iter().collect()));continue
        }
        if ch.is_alphabetic(){
            let start=p;p+=1;while p<c.len()&&(c[p].is_alphanumeric()||c[p]=='_'){p+=1}
            let n:String=c[start..p].iter().collect();let n=n.to_lowercase();
            out.push(if ["and","or","xor","mod"].contains(&n.as_str()){Token::Op(n)}else{Token::Name(n)});continue
        }
        let t=match ch{
            '+'|'-'|'*'|'/'|'^'=>Token::Op(ch.to_string()),
            '<'|'>'=>{if c.get(p+1)!=Some(&ch){return Err(tr("Use << or >>"))}p+=1;Token::Op(format!("{ch}{ch}"))},
            '('=>Token::LParen,')'=>Token::RParen,';'=>Token::Sep,'%'=>Token::Percent,'!'=>Token::Fact,
            _=>return Err(trf!("Invalid character: {0}",ch)),
        };out.push(t);p+=1;
    }
    let mut tokens=Vec::new();
    for token in out {
        if let Some(last)=tokens.last(){
            let left=matches!(last,Token::Number(_)|Token::RParen|Token::Percent|Token::Fact)||matches!(last,Token::Name(n) if n=="pi"||n=="e");
            let right=matches!(&token,Token::LParen|Token::Name(_))||(matches!(last,Token::RParen)&&matches!(&token,Token::Number(_)));
            if left&&right{tokens.push(Token::Op("*".into()))}
        }
        tokens.push(token);
    }
    tokens.push(Token::End);Ok(tokens)
}
struct Parser {tokens:Vec<Token>,at:usize,opt:Options,depth:usize}
impl Parser {
    fn peek(&self)->&Token{&self.tokens[self.at]}
    fn take(&mut self)->Token{let t=self.tokens[self.at].clone();self.at+=1;t}
    fn precedence(&self,op:&str)->u8{if !self.opt.precedence{return 1}match op{"or"=>1,"xor"=>2,"and"=>3,"<<"|">>"=>4,"+"|"-"=>5,"*"|"/"|"mod"=>6,"^"=>7,_=>0}}
    fn expr(&mut self,min:u8,previous:Option<Number>)->Result<Number,String>{
        self.depth+=1;if self.depth>64{return Err(tr("Too many parentheses"))}
        let mut left=self.atom(previous)?;
        loop {
            let op=if let Token::Op(s)=self.peek(){s.clone()}else{break};
            let prec=self.precedence(&op);if prec<min{break}self.take();
            let right=self.expr(prec+1,Some(left))?;
            left=binary(left,&op,right,self.opt)?;
        }
        self.depth-=1;Ok(left)
    }
    fn atom(&mut self,previous:Option<Number>)->Result<Number,String>{
        let token=self.take();
        let mut n=match token {
            Token::Number(s)=>parse_number(&s,self.opt)?,
            Token::Op(s) if s=="-"||s=="+"=>{
                if s=="-"&&self.opt.mode==Mode::Programmer&&self.opt.base==10&&self.peek()==&Token::Number("9223372036854775808".into()){
                    self.take();Number::Int(i64::MIN)
                }else{
                    let value=self.expr(if self.opt.precedence{7}else{2},previous)?;
                    if s=="-"{binary(parse_number("0",self.opt)?,"-",value,self.opt)?}else{value}
                }
            },
            Token::LParen=>{let v=self.expr(0,None)?;if self.take()!=Token::RParen{return Err(tr("Missing closing parenthesis"))}v},
            Token::Name(s)=>{
                if s=="pi"{result_mode(std::f64::consts::PI,self.opt)?}
                else if s=="e"{result_mode(std::f64::consts::E,self.opt)?}
                else {
                    if self.take()!=Token::LParen{return Err(tr("This function requires parentheses"))}
                    let mut args=vec![self.expr(0,None)?];
                    while self.peek()==&Token::Sep{self.take();args.push(self.expr(0,None)?)}
                    if self.take()!=Token::RParen{return Err(tr("Missing closing parenthesis"))}
                    function(&s,&args,self.opt)?
                }
            },
            _=>return Err(tr("Incomplete expression")),
        };
        loop {match self.peek(){
            Token::Fact=>{self.take();n=function("fact",&[n],self.opt)?},
            Token::Percent=>{self.take();let factor=previous.unwrap_or(parse_number("1",self.opt)?);n=binary(binary(n,"*",factor,self.opt)?,"/",parse_number("100",self.opt)?,self.opt)?},
            _=>break,
        }}
        Ok(n)
    }
}
pub fn evaluate(s:&str,opt:Options)->Result<Number,String>{
    if s.trim().is_empty(){return parse_number("0",opt)}
    let mut p=Parser{tokens:lex(s,opt)?,at:0,opt,depth:0};let result=p.expr(0,None)?;
    if p.peek()!=&Token::End{return Err(tr("Missing operator"))}Ok(result)
}

#[derive(Clone,Debug,Deserialize)]
pub struct Unit {pub id:usize,pub group:String,pub name:String,pub symbol:String,pub factor:f64,pub offset:f64,pub reciprocal:bool}
pub fn convert(x:f64,from:&Unit,to:&Unit)->Result<f64,String>{
    if from.group!=to.group{return Err(tr("Choose units from the same category"))}
    let si=if from.reciprocal{from.factor/x}else{x*from.factor+from.offset};
    let y=if to.reciprocal{to.factor/si}else{(si-to.offset)/to.factor};
    if y.is_finite(){Ok(y)}else{Err(tr("Conversion undefined"))}
}
pub fn statistics(v:&[f64])->Vec<(&'static str,f64)>{
    if v.is_empty(){return vec![]}
    let n=v.len() as f64;let sum:f64=v.iter().sum();let mean=sum/n;
    let squares:f64=v.iter().map(|x|x*x).sum();
    let ss:f64=v.iter().map(|x|(x-mean).powi(2)).sum();
    let mut sorted=v.to_vec();sorted.sort_by(f64::total_cmp);
    let median=if sorted.len()%2==0{(sorted[sorted.len()/2-1]+sorted[sorted.len()/2])/2.0}else{sorted[sorted.len()/2]};
    let mut mode=sorted[0];let(mut best,mut count)=(1,1);
    for i in 1..sorted.len(){if sorted[i]==sorted[i-1]{count+=1}else{count=1}if count>best{best=count;mode=sorted[i]}}
    let inv:f64=v.iter().map(|x|1.0/x).sum();
    vec![("Count",n),("Sum",sum),("Sum of squares",squares),("Sum of reciprocals",inv),
        ("Product",v.iter().product()),("Mean",mean),("Median",median),("Mode",mode),
        ("Geometric mean",v.iter().product::<f64>().powf(1.0/n)),("Harmonic mean",n/inv),
        ("Root mean square",(squares/n).sqrt()),("Variance",ss/n),("Standard deviation",(ss/n).sqrt()),
        ("Sample variance",ss/(n-1.0)),("Sample standard deviation",(ss/(n-1.0)).sqrt())]
}
#[cfg(test)]
mod tests {
    use super::*;
    fn e(s:&str)->f64{evaluate(s,Options::default()).unwrap().real()}
    #[test]fn precedence_and_brackets(){assert_eq!(e("2+3*4"),14.0);assert_eq!(e("(2+3)*4"),20.0);assert_eq!(e("2(3+4)"),14.0);assert_eq!(e("2pi"),2.0*std::f64::consts::PI);assert_eq!(e("-2^2"),-4.0);assert_eq!(e("2^3^2"),64.0)}
    #[test]fn decimals_are_exact(){let n=evaluate("0.1+0.2",Options{mode:Mode::Basic,..Default::default()}).unwrap();assert_eq!(n.raw(),"0.3")}
    #[test]fn percent_and_functions(){assert_eq!(e("200+10%"),220.0);assert_eq!(e("50%"),0.5);assert_eq!(e("sin(30)"),0.5);assert_eq!(e("cbrt(-27)"),-3.0);assert_eq!(e("ncr(5;2)"),10.0);assert!((e("0.5!")-0.886226925452758).abs()<1e-12)}
    #[test]fn integer_precision(){let o=Options{mode:Mode::Programmer,..Default::default()};assert_eq!(evaluate("9007199254740993+1",o).unwrap().raw(),"9007199254740994");assert_eq!(evaluate("9223372036854775807+1",o).unwrap().raw(),i64::MIN.to_string());assert_eq!(evaluate("-9223372036854775808",o).unwrap().raw(),i64::MIN.to_string());assert_eq!(shift(-1,-1),i64::MAX);assert_eq!(shift(1,64),0)}
    #[test]fn input_errors_do_not_panic(){for s in ["(","sin(","sin","1/0","2+","hello","1..3","1;2","sqrt(-1)"]{assert!(evaluate(s,Options::default()).is_err(),"{s}")}}
    #[test]fn temperature_and_data(){let u:Vec<Unit>=serde_json::from_str(include_str!("../units.json")).unwrap();let get=|id|u.iter().find(|u|u.id==id).unwrap();assert!((convert(0.0,get(28),get(79)).unwrap()-32.0).abs()<1e-10);assert_eq!(convert(1.0,get(145),get(21)).unwrap(),1024.0);assert_eq!(u.len(),340)}
}
