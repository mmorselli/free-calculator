use crate::i18n::tr;
pub const OPERATIONS: [&str; 17] = [
    "Future value", "Present value", "Simple interest", "Compound interest",
    "Investment duration", "Annuity: future value", "Annuity: payment", "Annuity: duration",
    "Loan: principal", "Loan: payment", "Loan: duration",
    "Perpetuity: principal", "Perpetuity: payment", "Effective annual rate",
    "Nominal rate", "Net present value (NPV)", "Internal rate of return (IRR)",
];
pub fn npv(flows:&[f64],rate:f64)->f64{flows.iter().enumerate().map(|(i,v)|v/(1.0+rate).powi(i as i32)).sum()}
pub fn irr(flows:&[f64])->Result<f64,String>{
    if !flows.iter().any(|x|*x<0.0)||!flows.iter().any(|x|*x>0.0){return Err(tr("Both positive and negative cash flows are required"))}
    let(mut a,mut b)=(0.00001,1.0);let(mut fa,mut fb)=(npv(flows,a),npv(flows,b));
    for _ in 0..200 {
        if fb.abs()<0.00001{return Ok(b)}
        let div=fb-fa;if div.abs()<1e-15{break}
        let c=b-fb*(b-a)/div;if !c.is_finite()||c<=-1.0{break}
        a=b;fa=fb;b=c;fb=npv(flows,b);
    }
    // Safeguarded fallback for conventional cash flows.
    let(mut lo,mut hi)=(-0.9999,1.0);let mut flo=npv(flows,lo);
    while flo.signum()==npv(flows,hi).signum()&&hi<1e6{hi=hi*2.0+1.0}
    if flo.signum()==npv(flows,hi).signum(){return Err(tr("No solution found for these cash flows"))}
    for _ in 0..200 {
        let mid=(lo+hi)/2.0;let f=npv(flows,mid);
        if f.abs()<0.00001{return Ok(mid)}
        if f.signum()==flo.signum(){lo=mid;flo=f}else{hi=mid}
    }
    Err(tr("IRR does not converge"))
}
pub fn calculate(op:usize,p:f64,n:f64,nominal:f64,per_year:f64,advance:bool,flows:&[f64])->Result<f64,String>{
    if ![p,n,nominal,per_year].iter().all(|v|v.is_finite())||per_year<=0.0{return Err(tr("Check the entered values"))}
    let r=nominal/100.0/per_year; if r<=-1.0{return Err(tr("Invalid periodic rate"))}
    let q=(1.0+r).powf(n);let timing=if advance{1.0+r}else{1.0};
    let annuity=if r==0.0{n}else{(q-1.0)/r*timing};
    let pv_annuity=annuity/q;
    if [5,6,8,9].contains(&op)&&n<0.0{return Err(tr("The number of periods must be positive"))}
    let value=match op {
        0=>p*q,1=>p/q,
        2=>if n>=0.0{p*n*r}else{p*(1.0/(1.0-n*r)-1.0)},
        3=>p*(q-1.0),
        4=>(n/p).ln()/(1.0+r).ln(),
        5=>p*annuity,6=>p/annuity,
        7=>if r==0.0{p/n}else{(1.0+p*r/(n*timing)).ln()/(1.0+r).ln()},
        8=>p*pv_annuity,9=>p/pv_annuity,
        10=>if r==0.0{p/n}else{-(1.0-p*r/(n*timing)).ln()/(1.0+r).ln()},
        11=>p/r,12=>p*r,
        13=>((1.0+nominal/100.0/per_year).powf(per_year)-1.0)*100.0,
        14=>((1.0+nominal/100.0).powf(1.0/per_year)-1.0)*per_year*100.0,
        15=>{if flows.is_empty(){return Err(tr("Enter the cash flows"))}npv(flows,r)},
        16=>irr(flows)?*100.0*per_year,
        _=>return Err(tr("Choose a calculation")),
    };
    if value.is_finite(){Ok(value)}else{Err(tr("Calculation undefined: check amounts, rate and duration"))}
}
#[cfg(test)]
mod tests{
    use super::*;
    #[test]fn investment(){assert!((calculate(0,1000.0,12.0,12.0,12.0,false,&[]).unwrap()-1126.8250301319698).abs()<1e-8)}
    #[test]fn zero_interest_loan(){assert_eq!(calculate(9,1200.0,12.0,0.0,12.0,false,&[]).unwrap(),100.0)}
    #[test]fn advance_annuity(){let a=calculate(5,100.0,12.0,12.0,12.0,true,&[]).unwrap();let b=calculate(5,100.0,12.0,12.0,12.0,false,&[]).unwrap();assert!((a/b-1.01).abs()<1e-12)}
    #[test]fn cash_flow(){assert!(npv(&[-100.0,110.0],0.1).abs()<1e-10);assert!((irr(&[-100.0,110.0]).unwrap()-0.1).abs()<1e-6)}
}
