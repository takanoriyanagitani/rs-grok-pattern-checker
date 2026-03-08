use std::io;

use io::BufWriter;
use io::Write;

use io::BufRead;

use grok::Grok;
use grok::Pattern;

pub struct GrokPattern {
    pub pattern: Pattern,
}

impl GrokPattern {
    pub fn match_to_writer<W>(&self, text: &str, wtr: &mut W) -> Result<(), io::Error>
    where
        W: FnMut(&str, &str) -> Result<(), io::Error>,
    {
        let om: Option<_> = self.pattern.match_against(text);
        let m = om.ok_or_else(|| io::Error::other("no match got"))?;
        for (key, val) in &m {
            wtr(key, val)?;
        }
        Ok(())
    }

    pub fn texts2match2writer<W, I>(&self, texts: I, wtr: &mut W) -> Result<(), io::Error>
    where
        I: Iterator<Item = Result<String, io::Error>>,
        W: FnMut(&str, &str) -> Result<(), io::Error>,
    {
        for rtxt in texts {
            let txt: String = rtxt?;
            self.match_to_writer(&txt, wtr)?;
        }
        Ok(())
    }

    pub fn reader2txts2match2writer<W, R>(&self, texts: R, wtr: &mut W) -> Result<(), io::Error>
    where
        R: BufRead,
        W: FnMut(&str, &str) -> Result<(), io::Error>,
    {
        let lines = texts.lines();
        self.texts2match2writer(lines, wtr)
    }

    pub fn stdin2txts2match2writer<W>(&self, wtr: &mut W) -> Result<(), io::Error>
    where
        W: FnMut(&str, &str) -> Result<(), io::Error>,
    {
        self.reader2txts2match2writer(io::stdin().lock(), wtr)
    }
}

pub fn kv2writer_new<W>(mut wtr: W) -> impl FnMut(&str, &str) -> Result<(), io::Error>
where
    W: Write,
{
    move |key: &str, val: &str| writeln!(&mut wtr, "{key}: {val}")
}

#[derive(Default)]
pub struct Builder {
    pub bldr: Grok,
}

impl Builder {
    pub fn add_pattern(&mut self, name: &str, pattern: &str) {
        self.bldr.add_pattern(name, pattern)
    }

    pub fn build(&self, pattern: &str, with_alias_only: bool) -> Result<GrokPattern, io::Error> {
        let pat: Pattern = self
            .bldr
            .compile(pattern, with_alias_only)
            .map_err(io::Error::other)?;
        Ok(GrokPattern { pattern: pat })
    }

    pub fn stdin2texts2match2stdout_default(
        &self,
        pattern: &str,
        with_alias_only: bool,
    ) -> Result<(), io::Error> {
        let pat: GrokPattern = self.build(pattern, with_alias_only)?;

        let o = io::stdout();
        let mut ol = o.lock();
        {
            let mut bw = BufWriter::new(&mut ol);
            let mut wtr = kv2writer_new(&mut bw);

            pat.stdin2txts2match2writer(&mut wtr)?;

            drop(wtr);
            bw.flush()?;
        }
        ol.flush()
    }
}
