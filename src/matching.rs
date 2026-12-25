#[cfg(test)]
mod probe {
    use super::*;
    #[test]
    fn probe() {
        let raw=std::fs::read("/tmp/claude-0/s/257461979871/scratchpad/g.json").unwrap();
        let n = crate::lists::parse_nexus(&raw).unwrap();
        println!("N {}", n.len());
        let c = crate::catalogue::builtin();
        for l in std::fs::read_to_string("/tmp/claude-0/s/257461979871/scratchpad/rev3/names.txt").unwrap().lines() {
            let (id,name)=l.split_once('|').unwrap();
            let g=InstalledGame{id:"x".into(),name:name.into(),store:if id.is_empty(){Store::Gog}else{Store::Steam},store_id:Some(if id.is_empty(){"0".into()}else{id.into()}),install_dir:None,launcher:None,has_workshop_data:false};
            let v:Vec<_>=links_for(&g,&c,&n).into_iter().filter(|l|l.kind!=LinkKind::Search).map(|l|format!("{}({:?})",l.url.replace("https://www.",""),l.mod_count)).collect();
            println!("P {name} [{id}] => {}", v.join(" , "));
        }
    }
    #[test]
    fn net(){ println!("D {:?}", crate::lists::download(crate::lists::NEXUS_URL).map(|b|b.len())); 
      println!("D {:?}", crate::lists::download(crate::lists::CATALOGUE_URL).map(|b|b.len())); }
}
