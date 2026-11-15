#![cfg_attr(target_os = "windows", windows_subsystem = "windows")]
mod engine;
mod finance;
mod interface;
mod i18n;
mod theme;
mod verification;
use eframe::egui::{self, Color32, RichText, Vec2, Align, Layout, Stroke, FontId};
use engine::{Mode, Angle, Number, Options};
use i18n::{tr, trf};
use serde::{Deserialize, Serialize};
use std::{collections::BTreeMap, path::PathBuf, sync::mpsc, time::{Duration, Instant}};

#[derive(Clone, Serialize, Deserialize)]
struct History {expression:String,result:String,mode:Mode}
#[derive(Clone, Serialize, Deserialize)]
struct Favorite {from:usize,to:usize}
#[derive(Deserialize)]
struct Constant {name:String,group:String,value:f64,symbol:String,unit:String}
#[derive(Clone, Serialize, Deserialize,Default)]
struct Rate {rate:f64,date:String}
#[derive(Serialize,Deserialize)]
#[serde(default)]
struct State {
    mode:Mode, angle:Angle, precedence:bool, grouping:bool, places:u32, format:u8, trim:bool,
    theme:u8, language:String, history:Vec<History>, memory:Vec<String>, tax:f64, markup:f64, discount:f64,
    interest:f64, schedule:f64, advance:bool, favorites:Vec<Favorite>,
    currency_from:String,currency_to:String,rates:BTreeMap<String,Rate>,
}
impl Default for State {fn default()->Self {Self{
    mode:Mode::Basic,angle:Angle::Degrees,precedence:true,grouping:true,places:3,format:0,trim:false,theme:2,language:"system".into(),
    history:vec![],memory:vec![],tax:20.0,markup:40.0,discount:10.0,interest:3.0,schedule:12.0,advance:false,
    favorites:vec![],currency_from:"GBP".into(),currency_to:"CAD".into(),rates:BTreeMap::new(),
}}}
struct CalcApp {
    state:State, expression:String, answer:String, error:String, just_equal:bool, base:u32,
    panel:u8, menu:bool, settings:bool, functions:bool, help:bool, memory_menu:bool, side_window:bool,
    constants:Vec<Constant>,constant_search:String,
    units:Vec<engine::Unit>,unit_group:String,unit_from:usize,unit_to:usize,unit_input:String,unit_search:String,
    finance_open:bool,finance_op:usize,principal:String,periods:String,flows:String,finance_result:String,
    rate_receiver:Option<mpsc::Receiver<Result<BTreeMap<String,Rate>,String>>>,currency_amount:String,
    rate_manual:String,status:String,data_path:PathBuf,last_save:Instant,
    screenshot:Option<PathBuf>,frames:u32,requested:bool,screenshot_index:usize,window_title:String,
}
impl CalcApp {
    fn new(cc:&eframe::CreationContext<'_>,screenshot:Option<PathBuf>)->Self {
        let data_path=std::env::current_exe().unwrap_or_else(|_|PathBuf::from(".")).with_file_name("calcolatrice-dati.json");
        let mut state:State=if screenshot.is_none(){std::fs::read_to_string(&data_path).ok().and_then(|s|serde_json::from_str(&s).ok()).unwrap_or_default()}else{State::default()};
        state.places=state.places.min(12);state.format=state.format.min(3);state.theme=state.theme.min(2);
        state.history.truncate(1000);
        i18n::initialize(i18n::directory_for_executable(&data_path), &state.language);
        let units:Vec<engine::Unit>=serde_json::from_str(include_str!("../units.json")).expect("Invalid built-in unit data");
        let find=|id|units.iter().position(|u|u.id==id).unwrap_or(0);
        let unit_from=find(28);let unit_to=find(79);
        #[cfg(target_os="windows")]
        if let Ok(bytes)=std::fs::read("C:/Windows/Fonts/segoeui.ttf"){
            let mut fonts=egui::FontDefinitions::default();
            fonts.font_data.insert("Segoe UI".into(),egui::FontData::from_owned(bytes).into());
            fonts.families.entry(egui::FontFamily::Proportional).or_default().insert(0,"Segoe UI".into());
            cc.egui_ctx.set_fonts(fonts);
        }
        let mut app=Self{state,expression:String::new(),answer:"0".into(),error:String::new(),just_equal:false,base:10,
            panel:0,menu:false,settings:false,functions:false,help:false,memory_menu:false,side_window:false,
            constants:serde_json::from_str(include_str!("../constants.json")).expect("Invalid built-in constants"),constant_search:String::new(),units,unit_group:"Temperature".into(),unit_from,unit_to,
            unit_input:"0".into(),unit_search:String::new(),finance_open:false,finance_op:0,principal:"1000".into(),periods:"12".into(),
            flows:"-1000; 300; 400; 500".into(),finance_result:String::new(),rate_receiver:None,currency_amount:"1".into(),
            rate_manual:String::new(),status:String::new(),data_path,last_save:Instant::now(),screenshot,frames:0,requested:false,screenshot_index:0,window_title:String::new()};
        if let Some(path)=app.screenshot.clone(){
            app.run_screenshot_checks(&path);
            app.state.language="en".into();i18n::select("en");
            app.change_mode(Mode::Scientific);
        }
        app
    }
    fn options(&self)->Options{Options{mode:self.state.mode,angle:self.state.angle,precedence:self.state.precedence,base:self.base}}
    fn value(&self)->Result<Number,String>{engine::evaluate(&self.expression,self.options())}
    fn entry(&self,n:Number)->String{if matches!(n,Number::Int(_)){n.display(self.base,0,0,true,false)}else{n.raw()}}
    fn recall(&mut self,raw:&str){match engine::evaluate(raw,Options{base:10,..self.options()}){Ok(n)=>self.expression=self.entry(n),Err(e)=>self.error=e}self.just_equal=false;}
    fn formatted(&self,n:Number)->String {
        n.display(self.base,if self.state.mode==Mode::Financial{1}else{self.state.format},
            if self.state.mode==Mode::Financial{2}else{self.state.places},self.state.trim,self.state.grouping)
    }
    fn clear(&mut self){self.expression.clear();self.answer="0".into();self.error.clear();self.just_equal=false}
    fn add_history(&mut self,expression:String,result:String){
        self.state.history.insert(0,History{expression,result,mode:self.state.mode});
        self.state.history.truncate(1000);
    }
    fn equals(&mut self){
        if self.expression.trim().is_empty(){return}
        let balance=self.expression.chars().fold(0i32,|n,c|n+if c=='('{1}else if c==')'{-1}else{0});
        if (1..=64).contains(&balance){self.expression.push_str(&")".repeat(balance as usize));}
        match self.value(){
            Ok(n)=>{let expr=self.expression.clone();self.answer=self.formatted(n);self.expression=self.entry(n);self.error.clear();self.just_equal=true;self.add_history(expr,n.raw())},
            Err(e)=>self.error=e,
        }
    }
    fn input(&mut self,text:&str){
        let op=["+","-","*","/","^"," mod "," and "," or "," xor "," << "," >> "].contains(&text);
        if self.just_equal&&!op&&text!="%"&&text!="!"{self.expression.clear()}
        self.just_equal=false;self.error.clear();
        if op&&self.expression.is_empty(){if text=="-"{self.expression.push('-')}return}
        if op&&text!="-"&&self.expression.trim_end().ends_with(['+','-','*','/','^']){
            self.expression=self.expression.trim_end().to_string();self.expression.pop();
        }
        if (text=="pi"||text=="e")&&self.expression.chars().last().is_some_and(|c|c.is_ascii_digit()||c==')'){
            self.expression.push('*');
        }
        self.expression.push_str(text);
    }
    fn apply(&mut self,name:&str){
        self.error.clear();self.just_equal=false;
        if self.expression.is_empty(){self.expression=format!("{}(",name);return}
        let ends_op=self.expression.trim_end().ends_with(['+','-','*','/','^','(']);
        if ends_op{self.expression.push_str(&format!("{}(",name));return}
        // Wrap the last complete operand, preserving the rest of the expression.
        let mut depth=0i32;let mut start=0;
        for(i,ch)in self.expression.char_indices().rev(){
            match ch{')'=>depth+=1,'('=>{if depth==0{start=i+1;break}depth-=1},'+'|'-'|'*'|'/'|'^' if depth==0=>{start=i+1;break},_=>{}}
        }
        let tail=self.expression[start..].to_string();
        self.expression.truncate(start);self.expression.push_str(&format!("{}({})",name,tail));
    }
    fn toggle_sign(&mut self){
        self.error.clear();self.just_equal=false;
        if self.expression.is_empty(){self.expression="-0".into();return}
        let chars:Vec<(usize,char)>=self.expression.char_indices().collect();
        let mut start=self.expression.len();
        for &(i,c) in chars.iter().rev(){
            if c.is_ascii_digit()||c=='.'||c==','||(self.state.mode==Mode::Programmer&&self.base==16&&c.is_ascii_hexdigit()){
                start=i;
            }else if self.state.mode!=Mode::Programmer&&(c=='e'||c=='E'){
                start=i;
            }else if (c=='+'||c=='-')&&i>0&&matches!(self.expression.as_bytes()[i-1],b'e'|b'E')&&self.state.mode!=Mode::Programmer{
                start=i;
            }else{break}
        }
        if start==self.expression.len(){self.apply("neg");return}
        if start>0&&self.expression.as_bytes()[start-1]==b'-'&&
            (start==1||matches!(self.expression.as_bytes()[start-2],b'+'|b'-'|b'*'|b'/'|b'^'|b'(')){
            self.expression.remove(start-1);
        }else{self.expression.insert(start,'-');}
    }
    fn memory_action(&mut self,action:&str){
        match action{
            "MC"=>self.state.memory.clear(),
            "MR"=>if let Some(v)=self.state.memory.first().cloned(){self.recall(&v)},
            "MS"=>match self.value(){Ok(n)=>self.state.memory.insert(0,n.raw()),Err(e)=>self.error=e},
            "M+"|"M−"=>{
                let old=self.state.memory.first().cloned().unwrap_or("0".into());
                match self.value().and_then(|n|engine::evaluate(&old,Options{base:10,..self.options()}).and_then(|a|engine::binary(a,if action=="M+"{"+"}else{"-"},n,self.options()))){
                    Ok(n)=>{if self.state.memory.is_empty(){self.state.memory.push(n.raw())}else{self.state.memory[0]=n.raw()}},
                    Err(e)=>self.error=e,
                }
            },_=>{}
        }
    }
    fn save_data(&mut self){
        if self.screenshot.is_some(){return}
        let result=(||->Result<(),String>{
            let json=serde_json::to_string_pretty(&self.state).map_err(|e|e.to_string())?;
            let temp=self.data_path.with_extension("tmp");
            std::fs::write(&temp,json).map_err(|e|e.to_string())?;
            std::fs::rename(&temp,&self.data_path).map_err(|e|e.to_string())
        })();
        if let Err(e)=result{self.status=trf!("Could not save data: {0}",e)}
        self.last_save=Instant::now();
    }
    fn change_mode(&mut self,mode:Mode){if self.state.mode!=mode{self.state.mode=mode;self.base=10;self.clear();self.functions=false}}
    fn keyboard(&mut self,ctx:&egui::Context){
        if self.settings||self.finance_open||self.help||self.memory_menu||self.side_window||ctx.wants_keyboard_input()||matches!(self.state.mode,Mode::Units|Mode::Currency){return}
        for event in ctx.input(|i|i.events.clone()){
            match event{
                egui::Event::Text(t)=>{if t=="="{self.equals()}else if t.chars().all(|c|c.is_ascii_digit()||"+-*/^().,%!ABCDEFabcdef".contains(c)){self.input(&t)}},
                egui::Event::Paste(t)=>{self.expression=t.trim().chars().take(4096).collect();self.just_equal=false;self.error.clear()},
                egui::Event::Copy=>ctx.copy_text(self.value().map(|n|n.raw()).unwrap_or_default()),
                egui::Event::Key{key,pressed:true,modifiers,..}=>match key{
                    egui::Key::Enter=>self.equals(),egui::Key::Escape=>self.clear(),
                    egui::Key::Backspace=>{self.expression.pop();self.just_equal=false;self.error.clear()},
                    egui::Key::Delete=>self.clear(),
                    egui::Key::C if modifiers.command=>ctx.copy_text(self.value().map(|n|n.raw()).unwrap_or_default()),
                    _=>{}
                },_=>{}
            }
        }
    }
    fn calculator(&mut self,ui:&mut egui::Ui){
        ui.horizontal_wrapped(|ui|{
            if self.state.mode==Mode::Scientific{
                for a in [Angle::Degrees,Angle::Radians,Angle::Gradians]{ui.selectable_value(&mut self.state.angle,a,tr(a.label()));}
                ui.separator();
                if ui.button(tr("Functions")).clicked(){self.functions=!self.functions}
                if ui.button(tr("π  Constants")).clicked(){self.panel=3;self.side_window=true}
            }else if self.state.mode==Mode::Financial{
                if ui.button(tr("Interest, loans and annuities")).clicked(){self.finance_open=true}
            }else if self.state.mode==Mode::Programmer{
                let old=self.base;
                for(b,l)in [(16,"HEX"),(10,"DEC"),(8,"OCT"),(2,"BIN")]{ui.selectable_value(&mut self.base,b,tr(l));}
                if old!=self.base{
                    if let Ok(n)=engine::evaluate(&self.expression,Options{base:old,..self.options()}){
                        self.expression=n.display(self.base,0,0,true,false);
                    }else{self.clear()}
                }
            }else{ui.label(RichText::new(tr("Everyday calculations")).weak());}
        });
        ui.add_space(16.0);
        let palette=theme::Palette::new(ui.visuals().dark_mode);
        egui::Frame::new().fill(palette.elevated).stroke(Stroke::new(1.0_f32,palette.border))
            .corner_radius(16).inner_margin(18).show(ui,|ui|{
                ui.set_min_height(70.0);
                let r=ui.add(egui::TextEdit::singleline(&mut self.expression).hint_text(RichText::new(tr("Enter an expression or use the keypad")).color(palette.muted))
                    .font(FontId::proportional(16.0)).frame(false).desired_width(f32::INFINITY));
                if r.changed(){self.just_equal=false;self.error.clear()}
                if r.lost_focus()&&ui.input(|i|i.key_pressed(egui::Key::Enter)){self.equals()}
                let result=if self.just_equal{self.answer.clone()}else{self.value().map(|n|self.formatted(n)).unwrap_or_else(|_|"…".into())};
                ui.allocate_ui_with_layout(Vec2::new(ui.available_width(),38.0),Layout::right_to_left(Align::Center),|ui|{
                    let text=RichText::new(result).size(30.0).strong();
                    ui.add(egui::Label::new(text).truncate());
                });
                if !self.error.is_empty(){ui.colored_label(Color32::from_rgb(210,60,60),&self.error);}
            });
        ui.add_space(8.0);
        ui.horizontal_wrapped(|ui|{
            for m in ["MC","MR","M+","M−","MS"]{if ui.button(tr(m)).on_hover_text(tr(match m{"MS"=>"Store a new value","M+"=>"Add to the first memory","M−"=>"Subtract from the first memory","MR"=>"Recall the first memory",_=>"Clear memory"})).clicked(){self.memory_action(m)}}
            if ui.button(trf!("Memory ({0})",self.state.memory.len())).clicked(){self.panel=1;self.side_window=true}
            if ui.button(tr("Copy")).clicked(){ui.ctx().copy_text(self.value().map(|n|n.raw()).unwrap_or_default())}
        });
        if self.state.mode==Mode::Programmer{
            if let Ok(Number::Int(n))=self.value(){
                ui.add_space(4.0);ui.horizontal_wrapped(|ui|{
                    ui.label(RichText::new(format!("HEX {:X}    OCT {:o}    DEC {}",n as u64,n as u64,n)).monospace().small());
                });
                egui::CollapsingHeader::new(tr("64 bit / ASCII")).show(ui,|ui|{
                    let bit_width=((ui.available_width()-45.0)/16.0).clamp(12.0,22.0);
                    for row in 0..4{ui.horizontal(|ui|{
                        ui.spacing_mut().item_spacing.x=3.0;
                        for col in 0..16{let bit=63-(row*16+col);let on=((n as u64)>>bit)&1!=0;
                            if ui.add_sized([bit_width,26.0],egui::Button::new(RichText::new(if on{"1"}else{"0"}).size(12.0)).selected(on)).on_hover_text(trf!("Bit {0}",bit)).clicked(){
                                self.expression=Number::Int(n^(1i64<<bit)).display(self.base,0,0,true,false);
                            }
                        }
                    });}
                    ui.label(format!("ASCII: {}",if (32..127).contains(&n){char::from(n as u8).to_string()}else{"—".into()}));
                    ui.horizontal_wrapped(|ui|{for code in 32u8..=126{if ui.small_button((code as char).to_string()).on_hover_text(format!("{code}")).clicked(){self.expression=Number::Int(code as i64).display(self.base,0,0,true,false)}}});
                });
            }
        }
        if self.functions {
            egui::Frame::new().inner_margin(8).show(ui,|ui|{
                ui.horizontal_wrapped(|ui|{
                    for f in ["sin","cos","tan","asin","acos","atan","sec","csc","cot","asec","acsc","acot","sinh","cosh","tanh","asinh","acosh","atanh","sech","csch","coth","asech","acsch","acoth","ln","log","log2","log8","log16","exp","pow2","pow8","pow10","pow16","abs","floor","ceil","frac","rad","deg"]{
                        if ui.small_button(tr(f)).clicked(){self.apply(f)}
                    }
                    for f in ["npr","ncr","root","log"]{if ui.small_button(format!("{f}(a;b)")).clicked(){self.input(&format!("{f}("))}}
                });
                ui.label(RichText::new(tr("Two arguments: ncr(5;2). Use a comma or a dot for decimals.")).small().weak());
            });
        }
        ui.add_space(8.0);
        let rows:Vec<Vec<&str>>=match self.state.mode {
            Mode::Scientific=>vec![
                vec!["x²","x³","√x","∛x","xʸ","n!"],
                vec!["sin","cos","tan","(",")","1/x"],
                vec!["π","e","%","CE","C","⌫"],
                vec!["ln","log","7","8","9","÷"],
                vec!["eˣ","10ˣ","4","5","6","×"],
                vec!["|x|","mod","1","2","3","−"],
                vec!["±",",","0","00","+","="],
            ],
            Mode::Programmer=>vec![
                vec!["AND","OR","XOR","NOT","<<",">>"],
                vec!["A","B","C₁₆","D","E","F"],
                vec!["ROL","ROR","%","CE","C","⌫"],
                vec!["(",")","7","8","9","÷"],
                vec!["x²","mod","4","5","6","×"],
                vec!["xʸ","1/x","1","2","3","−"],
                vec!["±","0","+","="],
            ],
            Mode::Financial=>vec![
                vec!["TAX+","TAX−","Discount","Markup"],
                vec!["%","CE","C","⌫"],vec!["1/x","x²","√x","÷"],
                vec!["7","8","9","×"],vec!["4","5","6","−"],
                vec!["1","2","3","+"],vec!["±","0",",","="],
            ],
            _=>vec![vec!["%","CE","C","⌫"],vec!["1/x","x²","√x","÷"],vec!["7","8","9","×"],
                vec!["4","5","6","−"],vec!["1","2","3","+"],vec!["±","0",",","="]],
        };
        let gap=8.0;
        let remaining=(ui.clip_rect().bottom()-ui.cursor().top()-12.0).max(0.0);
        let height=((remaining-gap*(rows.len()as f32-1.0))/rows.len()as f32).clamp(32.0,60.0);
        let width=ui.available_width();
        let (pad,_) = ui.allocate_exact_size(Vec2::new(width,(height+gap)*rows.len()as f32-gap),egui::Sense::hover());
        for (y,row) in rows.into_iter().enumerate() {
            let key_width=(width-gap*(row.len()as f32-1.0))/row.len()as f32;
            for (x,key) in row.into_iter().enumerate(){
                let enabled=if self.state.mode==Mode::Programmer{match key{"A"|"B"|"C₁₆"|"D"|"E"|"F"=>self.base==16,"8"|"9"=>self.base>=10,"2"|"3"|"4"|"5"|"6"|"7"=>self.base>=8,_=>true}}else{true};
                let rect=egui::Rect::from_min_size(pad.min+Vec2::new(x as f32*(key_width+gap),y as f32*(height+gap)),Vec2::new(key_width,height));
                let response=interface::keypad_button(ui,rect,key,enabled,false);
                if response.clicked(){self.press(key)}
            }
        }
    }

    fn press(&mut self,key:&str){
        match key{
            "="=>self.equals(),"C"=>self.clear(),"CE"=>{
                let mut depth=0;let mut cut=0;
                for(i,c)in self.expression.char_indices().rev(){if c==')'{depth+=1}else if c=='(' {if depth==0{cut=i+1;break}depth-=1}else if depth==0&&"+-*/^".contains(c){cut=i+1;break}}
                self.expression.truncate(cut);self.expression.push('0');self.just_equal=false;self.error.clear();
            },
            "⌫"=>{self.expression.pop();self.just_equal=false;self.error.clear()},
            "x²"=>self.apply("square"),"x³"=>self.apply("cube"),"√x"=>self.apply("sqrt"),"∛x"=>self.apply("cbrt"),
            "1/x"=>self.apply("inv"),"±"=>self.toggle_sign(),"n!"=>self.apply("fact"),"|x|"=>self.apply("abs"),
            "ln"|"log"|"sin"|"cos"|"tan"=>self.apply(key),"eˣ"=>self.apply("exp"),"10ˣ"=>self.apply("pow10"),
            "xʸ"=>self.input("^"),"×"=>self.input("*"),"÷"=>self.input("/"),"−"=>self.input("-"),
            "π"=>self.input("pi"),"mod"=>self.input(" mod "),
            "AND"=>self.input(" and "),"OR"=>self.input(" or "),"XOR"=>self.input(" xor "),
            "NOT"=>self.apply("not"),"ROL"=>self.apply("rol"),"ROR"=>self.apply("ror"),
            "<<"=>self.input(" << "),">>"=>self.input(" >> "),"C₁₆"=>self.input("C"),
            "TAX+"|"TAX−"|"Discount"|"Markup"=>{
                if let Ok(n)=self.value(){
                    let p=if key=="Discount"{self.state.discount}else if key=="Markup"{self.state.markup}else{self.state.tax};
                    let exp=match key{"TAX−"=>format!("({})*100/(100+{})",n.raw(),p),"Discount"=>format!("({})*(100-{})/100",n.raw(),p),_=>format!("({})*(100+{})/100",n.raw(),p)};
                    match engine::evaluate(&exp,self.options()){Ok(v)=>{self.add_history(format!("{} {}",n.raw(),key),v.raw());self.expression=v.raw();self.answer=self.formatted(v);self.just_equal=true},Err(e)=>self.error=e}
                }
            },
            _=>self.input(key),
        }
    }
    fn side_content(&mut self,ui:&mut egui::Ui){
        ui.horizontal_wrapped(|ui|{
            ui.selectable_value(&mut self.panel,0,tr("History"));ui.selectable_value(&mut self.panel,1,tr("Memory"));ui.selectable_value(&mut self.panel,2,tr("Statistics"));
            if self.state.mode==Mode::Scientific{ui.selectable_value(&mut self.panel,3,tr("Constants"));}
        });ui.separator();
        egui::ScrollArea::vertical().id_salt("side-content").show(ui,|ui|{
            match self.panel {
                0=>{
                    if self.state.history.is_empty(){empty(ui,"No calculations yet","Results will appear here. Select one to reuse it.")}
                    else {
                        if ui.small_button(tr("Clear history")).clicked(){self.state.history.clear()}
                        let mut reuse=None;
                        for(i,h)in self.state.history.iter().enumerate(){
                            if interface::history_card(ui,&format!("{} =",history_expression(&h.expression)),&h.result).clicked(){reuse=Some(i)}
                        }
                        if let Some(i)=reuse {let h=self.state.history[i].clone();self.change_mode(h.mode);self.recall(&h.result)}
                    }
                },
                1=>{
                    if self.state.memory.is_empty(){empty(ui,"Memory is empty","MS stores the result. M+ and M− change the first value.")}
                    let(mut selected,mut remove)=(None,None);
                    for(i,value)in self.state.memory.iter().enumerate(){ui.horizontal(|ui|{
                        if ui.button(RichText::new(value).size(21.0)).clicked(){selected=Some(value.clone())}
                        if ui.small_button(tr("×")).on_hover_text(tr("Remove value")).clicked(){remove=Some(i)}
                    });}
                    if let Some(v)=selected{self.recall(&v)}
                    if let Some(i)=remove{self.state.memory.remove(i);}
                },
                2=>{
                    ui.label(RichText::new(tr("Calculated from the values in memory")).weak());
                    let values:Vec<f64>=self.state.memory.iter().filter_map(|s|s.parse().ok()).collect();
                    if values.is_empty(){empty(ui,"Add your data","Store several values with MS to calculate the mean, deviation and other statistics.")}
                    for(name,value)in engine::statistics(&values){
                        ui.label(RichText::new(tr(name)).small().weak());
                        let label=if value.is_finite(){Number::Real(value).display(10,0,3,true,true)}else{tr("Undefined")};
                        if ui.button(label).clicked()&&value.is_finite(){self.expression=value.to_string();self.just_equal=false}
                        ui.add_space(5.0);
                    }
                },
                _=>{
                    ui.add(egui::TextEdit::singleline(&mut self.constant_search).hint_text(tr("Search constants…")));
                    let needle=self.constant_search.to_lowercase();let mut selected=None;
                    for c in &self.constants {
                        if !needle.is_empty()&&!format!("{} {} {} {}",tr(&c.name),c.name,c.symbol,tr(&c.group)).to_lowercase().contains(&needle){continue}
                        ui.add_space(8.0);
                        ui.label(RichText::new(tr(&c.name)).small());
                        if ui.button(format!("{} = {}",c.symbol,c.value)).on_hover_text(&c.unit).clicked(){selected=Some(c.value)}
                        if !c.unit.is_empty(){ui.label(RichText::new(&c.unit).small().weak());}
                        ui.separator();
                    }
                    if let Some(v)=selected{self.input(&format!("({})",v))}

                }
            }
        });
    }
    fn converter(&mut self,ui:&mut egui::Ui){
        ui.add_space(8.0);
        let mut groups:Vec<String>=self.units.iter().map(|u|u.group.clone()).collect();groups.sort();groups.dedup();
        let old=self.unit_group.clone();
        egui::ComboBox::from_id_salt("unit-group").selected_text(group_name(&self.unit_group)).width(240.0).show_ui(ui,|ui|{
            for group in &groups{ui.selectable_value(&mut self.unit_group,group.clone(),group_name(group));}
        });
        if old!=self.unit_group{if let Some(i)=self.units.iter().position(|u|u.group==self.unit_group){self.unit_from=i;self.unit_to=i;}}
        ui.add_space(20.0);
        ui.label(RichText::new(tr("FROM")).small().weak());
        unit_combo(ui,"from",&mut self.unit_from,&self.units,&self.unit_group,&mut self.unit_search);
        ui.add(egui::TextEdit::singleline(&mut self.unit_input).font(FontId::proportional(34.0)).desired_width(f32::INFINITY));
        ui.add_space(10.0);
        if ui.button(tr("Swap")).clicked(){std::mem::swap(&mut self.unit_from,&mut self.unit_to)}
        ui.add_space(10.0);
        ui.label(RichText::new(tr("TO")).small().weak());
        unit_combo(ui,"to",&mut self.unit_to,&self.units,&self.unit_group,&mut self.unit_search);
        let result=engine::evaluate(&self.unit_input,Options::default()).and_then(|v|engine::convert(v.real(),&self.units[self.unit_from],&self.units[self.unit_to]));
        match result{
            Ok(v)=>{
                ui.add_space(10.0);ui.label(RichText::new(Number::Real(v).display(10,0,6,true,true)).size(40.0).strong().color(theme::Palette::new(ui.visuals().dark_mode).accent));
                ui.horizontal_wrapped(|ui|{
                    if ui.button(tr("Copy result")).clicked(){ui.ctx().copy_text(v.to_string())}
                    if ui.button(tr("Add to favorites")).clicked(){
                        let from=self.units[self.unit_from].id;let to=self.units[self.unit_to].id;
                        if !self.state.favorites.iter().any(|f|f.from==from&&f.to==to){self.state.favorites.push(Favorite{from,to})}
                    }
                });
                let one=engine::convert(1.0,&self.units[self.unit_from],&self.units[self.unit_to]).unwrap_or(0.0);
                ui.label(RichText::new(format!("1 {} = {} {}",self.units[self.unit_from].symbol,Number::Real(one).display(10,0,6,true,true),self.units[self.unit_to].symbol)).weak());
            },Err(e)=>{ui.colored_label(Color32::from_rgb(200,60,60),e);}
        }
        ui.add_space(30.0);ui.separator();ui.label(RichText::new(tr("Favorite conversions")).strong());
        let mut select=None;let mut remove=None;
        for(i,f)in self.state.favorites.iter().enumerate(){
            let a=self.units.iter().position(|u|u.id==f.from);let b=self.units.iter().position(|u|u.id==f.to);
            if let(Some(a),Some(b))=(a,b){ui.horizontal(|ui|{
                if ui.button(format!("{} → {}",unit_name(&self.units[a]),unit_name(&self.units[b]))).clicked(){select=Some((a,b))}
                if ui.small_button(tr("×")).clicked(){remove=Some(i)}
            });}
        }
        if let Some((a,b))=select{self.unit_from=a;self.unit_to=b;self.unit_group=self.units[a].group.clone()}
        if let Some(i)=remove{self.state.favorites.remove(i);}
        ui.add_space(20.0);ui.label(RichText::new(tr("340 units · 26 categories")).small().weak());
    }
    fn fetch_rates(&mut self){
        let(tx,rx)=mpsc::channel();self.rate_receiver=Some(rx);self.status=tr("Updating exchange rates…");
        std::thread::spawn(move||{
            let result=(||->Result<BTreeMap<String,Rate>,String>{
                let response=ureq::get("https://api.frankfurter.dev/v2/rates?base=EUR").timeout(Duration::from_secs(20)).call().map_err(|e|trf!("Connection failed: {0}",e))?;
                let json:serde_json::Value=response.into_json().map_err(|e|trf!("Invalid response: {0}",e))?;
                let rows=json.as_array().ok_or(tr("Unrecognized exchange rate format"))?;
                let mut rates=BTreeMap::new();
                for row in rows{
                    if let(Some(code),Some(rate),Some(date))=(row["quote"].as_str(),row["rate"].as_f64(),row["date"].as_str()){
                        if rate.is_finite()&&rate>0.0{rates.insert(code.to_uppercase(),Rate{rate,date:date.to_string()});}
                    }
                }
                if rates.is_empty(){return Err(tr("No exchange rates available"))}
                let date=rates.values().map(|r|r.date.clone()).max().unwrap_or_default();
                rates.insert("EUR".into(),Rate{rate:1.0,date});
                Ok(rates)
            })();let _=tx.send(result);
        });
    }
    fn currency(&mut self,ui:&mut egui::Ui){
        let mut codes:Vec<String>=["EUR","USD","GBP","CAD","CHF","JPY","AUD","CNY","INR","BRL","NZD","SEK","NOK","DKK","PLN"].iter().map(|s|s.to_string()).collect();
        codes.extend(self.state.rates.keys().cloned());codes.sort();codes.dedup();
        ui.add_space(16.0);ui.label(tr("Amount"));
        ui.add(egui::TextEdit::singleline(&mut self.currency_amount).font(FontId::proportional(32.0)));
        ui.add_space(16.0);
        let old_pair=(self.state.currency_from.clone(),self.state.currency_to.clone());
        ui.horizontal_wrapped(|ui|{
            for (id,target)in [("currency-from",&mut self.state.currency_from),("currency-to",&mut self.state.currency_to)]{
                egui::ComboBox::from_id_salt(id).width(150.0).selected_text(target.clone()).show_ui(ui,|ui|{
                    for c in &codes{ui.selectable_value(target,c.clone(),c);}
                });
            }
            if ui.button(tr("Swap")).on_hover_text(tr("Swap currencies")).clicked(){std::mem::swap(&mut self.state.currency_from,&mut self.state.currency_to);self.rate_manual.clear()}
        });
        ui.add_space(16.0);
        if old_pair!=(self.state.currency_from.clone(),self.state.currency_to.clone()){self.rate_manual.clear()}
        let a=self.state.rates.get(&self.state.currency_from).cloned();let b=self.state.rates.get(&self.state.currency_to).cloned();
        let manual=if self.rate_manual.trim().is_empty(){None}else{self.rate_manual.replace(',',".").parse::<f64>().ok().filter(|r|r.is_finite()&&*r>0.0)};
        let rate=if self.state.currency_from==self.state.currency_to{Some(1.0)}else if !self.rate_manual.trim().is_empty(){manual}else{a.as_ref().zip(b.as_ref()).map(|(a,b)|b.rate/a.rate)};
        if let Some(rate)=rate{
            match engine::evaluate(&self.currency_amount,Options::default()){
                Ok(n)=>{
                    let value=n.real()*rate;
                    ui.label(RichText::new(format!("{} {}",Number::Real(value).display(10,1,2,false,true),self.state.currency_to)).size(38.0).strong().color(theme::Palette::new(ui.visuals().dark_mode).accent));
                    if ui.button(tr("Copy result")).clicked(){ui.ctx().copy_text(value.to_string())}
                    ui.label(format!("1 {} = {} {}",self.state.currency_from,Number::Real(rate).display(10,0,6,true,true),self.state.currency_to));
                },Err(e)=>{ui.colored_label(Color32::from_rgb(200,60,60),e);}
            }
        }else{empty(ui,"Exchange rates are not available yet","Update the rates or enter an exchange rate manually.");}
        ui.add_space(20.0);
        if ui.add_enabled(self.rate_receiver.is_none(),egui::Button::new(tr("Update rates online"))).clicked(){self.fetch_rates()}
        if manual.is_some(){ui.label(tr("Manual exchange rate"));}
        else if let Some((a,b))=a.as_ref().zip(b.as_ref()){ui.label(RichText::new(trf!("Rate dates: {0} / {1}",a.date,b.date)).small().weak());}
        egui::CollapsingHeader::new(tr("Enter an exchange rate manually")).show(ui,|ui|{
            ui.label(trf!("How many {0} are equivalent to 1 {1}?",self.state.currency_to,self.state.currency_from));
            ui.text_edit_singleline(&mut self.rate_manual);
            if !self.rate_manual.trim().is_empty()&&manual.is_none(){ui.colored_label(Color32::from_rgb(200,60,60),tr("Enter a valid positive exchange rate"));}
        });
        ui.add_space(20.0);ui.hyperlink_to(tr("Reference rates · Frankfurter"),"https://frankfurter.dev/");
        ui.label(RichText::new(tr("Updating requires an Internet connection. Downloaded rates remain available offline, with their dates.")).small().weak());
    }
    fn finance_window(&mut self,ctx:&egui::Context){
        let mut open=self.finance_open;
        egui::Window::new(tr("Financial calculations")).id(egui::Id::new("finance-window")).open(&mut open).default_width(550.0).resizable(true).show(ctx,|ui|{
            egui::ComboBox::from_id_salt("finance-op").selected_text(tr(finance::OPERATIONS[self.finance_op])).width(300.0).show_ui(ui,|ui|{
                for(i,label)in finance::OPERATIONS.iter().enumerate(){ui.selectable_value(&mut self.finance_op,i,tr(label));}
            });
            ui.add_space(12.0);
            egui::Grid::new("finance-inputs").spacing([20.0,12.0]).show(ui,|ui|{
                ui.label(tr("Annual interest rate (%)"));ui.add(egui::DragValue::new(&mut self.state.interest).speed(0.1));ui.end_row();
                ui.label(tr("Payments per year"));schedule_combo(ui,&mut self.state.schedule);ui.end_row();
                ui.label(tr("Payments in advance"));ui.checkbox(&mut self.state.advance,tr("Beginning of period"));ui.end_row();
                if self.finance_op<13{
                    ui.label(tr(match self.finance_op{1=>"Future value",5|8|11=>"Payment",6|7=>"Target future value",_=>"Principal / amount"}));
                    ui.text_edit_singleline(&mut self.principal);ui.end_row();
                    if self.finance_op<11{
                        ui.label(tr(match self.finance_op{4=>"Final value",7|10=>"Periodic payment",_=>"Number of periods"}));
                        ui.text_edit_singleline(&mut self.periods);ui.end_row();
                    }
                }
            });
            if self.finance_op>=15{
                ui.label(tr("Cash flows, starting at period 0. Separate them with semicolons or newlines."));
                ui.add(egui::TextEdit::multiline(&mut self.flows).desired_rows(3).desired_width(f32::INFINITY));
            }
            if ui.button(RichText::new(tr("Calculate")).strong()).clicked(){
                let parse=|s:&str|engine::evaluate(s,Options::default()).map(|n|n.real());
                let result=(||{
                    let p=parse(&self.principal)?;let n=parse(&self.periods)?;
                    let flows:Vec<f64>=if self.finance_op>=15{self.flows.split([';','\n']).filter(|s|!s.trim().is_empty()).map(parse).collect::<Result<_,_>>()?}else{vec![]};
                    finance::calculate(self.finance_op,p,n,self.state.interest,self.state.schedule,self.state.advance,&flows)
                })();
                match result {
                    Ok(v)=>{self.finance_result=Number::Real(v).display(10,1,if self.finance_op==16{6}else{2},false,true);self.add_history(finance::OPERATIONS[self.finance_op].into(),v.to_string());}
                    Err(e)=>self.finance_result=e,
                }
            }
            ui.add_space(12.0);ui.label(RichText::new(&self.finance_result).size(26.0).strong());
            if !self.finance_result.is_empty()&&ui.button(tr("Copy")).clicked(){ctx.copy_text(self.finance_result.clone())}
            ui.label(RichText::new(tr("The periodic rate is the annual rate divided by the number of payments. NPV includes the first cash flow at period 0.")).small().weak());
        });self.finance_open=open;
    }
    fn settings_window(&mut self,ctx:&egui::Context){
        let mut open=self.settings;
        egui::Window::new(tr("Settings")).id(egui::Id::new("settings-window")).open(&mut open).default_width(510.0).max_width((ctx.screen_rect().width()-60.0).max(300.0)).vscroll(true).show(ctx,|ui|{
            ui.label(RichText::new(tr("Language")).strong());
            let previous=self.state.language.clone();
            let options=i18n::options();
            let system_label=trf!("System language ({0})",i18n::system_locale());
            let selected=if self.state.language=="system"{system_label.clone()}else{
                options.iter().find(|(code,_)|code==&self.state.language).map(|(_,name)|name.clone())
                    .unwrap_or_else(||trf!("English (fallback for {0})",self.state.language))
            };
            egui::ComboBox::from_id_salt("language").width(300.0).selected_text(selected).show_ui(ui,|ui|{
                ui.selectable_value(&mut self.state.language,"system".into(),system_label);
                for(code,name)in options{ui.selectable_value(&mut self.state.language,code,name);}
            });
            if previous!=self.state.language{
                i18n::select(&self.state.language);self.error.clear();self.status.clear();self.save_data();
            }
            ui.label(RichText::new(trf!("Current language: {0}",i18n::active_name())).small().weak());
            if ui.button(tr("Reload language files")).clicked(){i18n::reload(&self.state.language);}
            ui.label(RichText::new(tr("Edit the JSON files in the languages folder and reload them to apply your changes.")).small().weak());
            ui.label(RichText::new(i18n::directory().display().to_string()).small().weak());
            let warnings=i18n::warnings();
            if !warnings.is_empty(){
                ui.colored_label(theme::Palette::new(ui.visuals().dark_mode).danger,tr("Some language files or entries are invalid. Missing translations use English."));
                egui::CollapsingHeader::new(tr("Language files")).show(ui,|ui|{for warning in warnings{ui.label(warning);}});
            }
            ui.separator();
            ui.label(RichText::new(tr("Appearance")).strong());
            ui.horizontal(|ui|{for(v,l)in [(0,"System"),(1,"Light"),(2,"Dark")]{ui.selectable_value(&mut self.state.theme,v,tr(l));}});
            ui.separator();ui.label(RichText::new(tr("Numbers and calculations")).strong());
            ui.checkbox(&mut self.state.precedence,tr("Respect operator precedence"));
            ui.checkbox(&mut self.state.grouping,tr("Group thousands"));
            ui.checkbox(&mut self.state.trim,tr("Remove trailing zeros"));
            egui::ComboBox::from_id_salt("format").selected_text(tr(["Automatic","Fixed decimal","Scientific notation","Engineering notation"][self.state.format as usize])).show_ui(ui,|ui|{
                for(i,l)in ["Automatic","Fixed decimal","Scientific notation","Engineering notation"].iter().enumerate(){ui.selectable_value(&mut self.state.format,i as u8,tr(l));}
            });
            ui.add(egui::Slider::new(&mut self.state.places,0..=12).text(tr("Scientific decimal places")));
            ui.separator();ui.label(RichText::new(tr("Custom financial rates")).strong());
            egui::Grid::new("settings-rates").show(ui,|ui|{
                for(label,value)in [("Tax (%)",&mut self.state.tax),("Markup (%)",&mut self.state.markup),("Discount (%)",&mut self.state.discount)]{
                    ui.label(tr(label));ui.add(egui::DragValue::new(value).speed(0.1));ui.end_row();
                }
            });
            ui.separator();
            ui.label(tr("Memory, history, preferences and rates are saved next to the application."));
            if ui.button(tr("Save now")).clicked(){self.save_data();if self.status.is_empty(){self.status=tr("Data saved")}}
        });self.settings=open;
    }
}
impl eframe::App for CalcApp {
    fn update(&mut self,ctx:&egui::Context,_frame:&mut eframe::Frame){
        self.frames+=1;
        let title=tr("Calculator");
        if self.window_title!=title{ctx.send_viewport_cmd(egui::ViewportCommand::Title(title.clone()));self.window_title=title;}
        if let Some(path)=self.screenshot.clone(){
            for event in ctx.input(|i|i.events.clone()){
                if let egui::Event::Screenshot{image,..}=event {
                    if let Some(parent)=path.parent(){let _=std::fs::create_dir_all(parent);}
                    let bytes:Vec<u8>=image.pixels.iter().flat_map(|p|p.to_array()).collect();
                    let names=["scientific","programmer","financial","units","currency"];
                    let index=self.screenshot_index%16;
                    let mut output=match index {
                        0..=4=>path.with_file_name(format!("{}.png",names[index])),
                        5=>path.clone(),
                        6..=10=>path.with_file_name(format!("{}-light.png",names[index-6])),
                        11=>path.with_file_name("basic-light.png"),
                        12=>path.with_file_name("compact-dark.png"),
                        13=>path.with_file_name("compact-light.png"),
                        14=>path.with_file_name("history-dark.png"),
                        _=>path.with_file_name("history-light.png"),
                    };
                    if self.screenshot_index>=16{output=output.with_file_name(format!("it-{}",output.file_name().unwrap().to_string_lossy()));}
                    if self.screenshot_index>=32{output=path.with_file_name(if self.screenshot_index==32{"settings-en.png"}else{"settings-it.png"});}
                    match image::save_buffer(&output,&bytes,image.width() as u32,image.height() as u32,image::ColorType::Rgba8){
                        Ok(())=>{
                            self.screenshot_index+=1;
                            if self.screenshot_index>=34{ctx.send_viewport_cmd(egui::ViewportCommand::Close);}
                            else {
                                self.prepare_screenshot_frame(ctx);
                                self.frames=0;self.requested=false;
                            }
                        }
                        Err(e)=>{eprintln!("Screenshot failed: {e}");ctx.send_viewport_cmd(egui::ViewportCommand::Close);}
                    }
                }
            }
            if self.frames>=30&&!self.requested{ctx.send_viewport_cmd(egui::ViewportCommand::Screenshot(Default::default()));self.requested=true}
            ctx.request_repaint_after(Duration::from_millis(16));
        }
        if let Some(rx)=&self.rate_receiver{
            match rx.try_recv(){
                Ok(Ok(rates))=>{self.state.rates=rates;self.rate_manual.clear();self.status=tr("Rates updated and available offline");self.rate_receiver=None;self.save_data()},
                Ok(Err(e))=>{self.status=e;self.rate_receiver=None},
                Err(mpsc::TryRecvError::Disconnected)=>{self.status=tr("Update interrupted");self.rate_receiver=None},
                _=>{ctx.request_repaint_after(Duration::from_millis(100));}
            }
        }
        let dark=match self.state.theme{2=>true,1=>false,_=>ctx.input(|i|i.raw.system_theme==Some(egui::Theme::Dark))};
        theme::apply(ctx,dark);
        self.keyboard(ctx);
        self.draw_interface(ctx);
        if self.finance_open{self.finance_window(ctx)}
        if self.settings{self.settings_window(ctx)}
        if self.help{
            egui::Window::new(tr("How to use")).id(egui::Id::new("help-window")).open(&mut self.help).default_width(470.0).show(ctx,|ui|{
                ui.label(tr("Type directly into the display or use the keypad."));
                ui.label(tr("Enter = calculate · Esc = clear · Backspace = delete a digit"));
                ui.label(tr("Ctrl+C / Ctrl+V = copy / paste. Both a dot and a comma are accepted as decimal separators."));
                ui.label(tr("Examples: (2+3)*4 · sin(30) · ncr(5;2) · 200+10%"));
                ui.label(tr("DEG: degrees · RAD: radians · GRAD: gradians."));
                ui.label(tr("Programmer: 64-bit integers, bases 2/8/10/16 and logical shifts."));
                ui.label(tr("MS adds a value to memory. M+ and M− change the first value; statistics use all values."));
                ui.label(tr("For units and currencies, enter the value in the dedicated field."));
            });
        }
        if self.last_save.elapsed()>Duration::from_secs(5){self.save_data()}
    }
    fn on_exit(&mut self,_gl:Option<&eframe::glow::Context>){self.save_data()}
}
fn empty(ui:&mut egui::Ui,title:&str,subtitle:&str){ui.add_space(28.0);ui.label(RichText::new(tr(title)).size(19.0).strong());ui.add_space(6.0);ui.label(RichText::new(tr(subtitle)).size(14.0).weak());ui.add_space(20.0);}
fn schedule_combo(ui:&mut egui::Ui,value:&mut f64){
    egui::ComboBox::from_id_salt("schedule").selected_text(format!("{value:.0}")).show_ui(ui,|ui|{
        for(n,l)in [(1.0,"Yearly · 1"),(2.0,"Half-yearly · 2"),(4.0,"Quarterly · 4"),(12.0,"Monthly · 12"),(52.0,"Weekly · 52"),(365.0,"Daily · 365")]{ui.selectable_value(value,n,tr(l));}
    });
}
fn unit_combo(ui:&mut egui::Ui,id:&str,selected:&mut usize,units:&[engine::Unit],group:&str,search:&mut String){
    egui::ComboBox::from_id_salt(id).selected_text(unit_name(&units[*selected])).width(ui.available_width().min(350.0)).height(300.0).show_ui(ui,|ui|{
        ui.add(egui::TextEdit::singleline(search).hint_text(tr("Search units…")));
        let needle=search.to_lowercase();
        for(i,u)in units.iter().enumerate(){let name=unit_name(u);if u.group==group&&(needle.is_empty()||name.to_lowercase().contains(&needle)){ui.selectable_value(selected,i,name);}}
    });
}
fn unit_name(u:&engine::Unit)->String { format!("{}  {}",tr(&u.name),u.symbol) }
fn group_name(group:&str)->String { tr(group) }
fn history_expression(expression:&str)->String {
    for action in ["Discount","Markup","TAX+","TAX−"] {
        if let Some(value)=expression.strip_suffix(&format!(" {action}")){return format!("{} {}",value,tr(action));}
    }
    tr(expression)
}
fn main()->eframe::Result<()> {
    let mut args=std::env::args().skip(1);let mut screenshot=None;
    while let Some(arg)=args.next(){if arg=="--screenshot"{if let Some(path)=args.next(){screenshot=Some(PathBuf::from(path))}else{eprintln!("Usage: --screenshot file.png");return Ok(())}}}
    let icon=eframe::icon_data::from_png_bytes(include_bytes!("../assets/icon.png"))
        .expect("Invalid application PNG icon");
    let mut viewport=egui::ViewportBuilder::default().with_title("Calculator").with_icon(icon).with_inner_size([980.0,760.0]).with_min_inner_size([460.0,600.0]).with_decorations(false);
    if screenshot.is_some(){
        viewport=viewport.with_active(false);
        #[cfg(target_os="windows")]
        {viewport=viewport.with_window_level(egui::WindowLevel::AlwaysOnBottom);}
    }
    let mut options=eframe::NativeOptions{viewport,renderer:eframe::Renderer::Glow,..Default::default()};
    #[cfg(target_os="macos")]
    if screenshot.is_some(){
        options.event_loop_builder=Some(Box::new(|builder|{
            use winit::platform::macos::EventLoopBuilderExtMacOS;
            builder.with_activate_ignoring_other_apps(false);
        }));
    }
    #[cfg(not(target_os="macos"))]
    {let _=&mut options;}
    eframe::run_native("Calculator",options,Box::new(move|cc|Ok(Box::new(CalcApp::new(cc,screenshot)))))
}
