use day_01::Day1;
use day_02::Day2;
use day_03::Day3;
use day_04::Day4;
use day_05::Day5;
use day_06::Day6;
use day_07::Day7;
use day_08::Day8;
use day_09::Day9;
use day_10::Day10;
use day_11::Day11;
use day_12::Day12;
use day_13::Day13;
use day_14::Day14;
use day_15::Day15;
use day_16::Day16;
use day_17::Day17;
use day_18::Day18;
use day_19::Day19;
use day_20::Day20;
use day_21::Day21;
use day_22::Day22;
use day_23::Day23;
use day_24::Day24;
use day_25::Day25;
use puzzle::*;
use qtbridge::{QApp, qobject};
use std::{cell::OnceCell, rc::Rc};

#[derive(Default, Clone)]
pub struct DayItem {
    inner: Option<Rc<dyn Day>>,
    date: OnceCell<Option<String>>,
}

impl DayItem {
    fn new<D: 'static + Day + Default>() -> Self {
        let inner = Rc::new(<D as Default>::default());
        Self {
            inner: Some(inner),
            date: Default::default(),
        }
    }
}

#[qobject]
impl DayItem {
    qproperty!("date", Read = date);

    pub fn date(&self) -> String {
        self.date
            .get_or_init(|| self.inner.as_deref().map(ToString::to_string))
            .clone()
            .unwrap_or_default()
    }
}

#[derive(Copy, Clone, Debug, Default)]
enum Part {
    #[default]
    First,
    Second,
}

pub struct Backend {
    selected_day: i32,
    selected_part: Option<Part>,
    days: [DayItem; 25],
    input: String,
    output: String,
}

impl Default for Backend {
    fn default() -> Self {
        Self {
            selected_day: 1,
            selected_part: Some(Default::default()),
            days: [
                DayItem::new::<Day1>(),
                DayItem::new::<Day2>(),
                DayItem::new::<Day3>(),
                DayItem::new::<Day4>(),
                DayItem::new::<Day5>(),
                DayItem::new::<Day6>(),
                DayItem::new::<Day7>(),
                DayItem::new::<Day8>(),
                DayItem::new::<Day9>(),
                DayItem::new::<Day10>(),
                DayItem::new::<Day11>(),
                DayItem::new::<Day12>(),
                DayItem::new::<Day13>(),
                DayItem::new::<Day14>(),
                DayItem::new::<Day15>(),
                DayItem::new::<Day16>(),
                DayItem::new::<Day17>(),
                DayItem::new::<Day18>(),
                DayItem::new::<Day19>(),
                DayItem::new::<Day20>(),
                DayItem::new::<Day21>(),
                DayItem::new::<Day22>(),
                DayItem::new::<Day23>(),
                DayItem::new::<Day24>(),
                DayItem::new::<Day25>(),
            ],
            input: String::new(),
            output: String::new(),
        }
    }
}

#[qobject]
impl Backend {
    qproperty!("day", Read = get_day, Write = set_day, Notify = day_changed);

    pub fn get_day(&self) -> i32 {
        self.selected_day
    }

    pub fn set_day(&mut self, value: i32) {
        self.selected_day = value;
        self.day_changed();
        self.clear();
    }

    #[qsignal]
    pub fn day_changed(&mut self);

    qproperty!("dateLabel", Read = get_date_label, Notify = day_changed);

    pub fn get_date_label(&self) -> String {
        usize::try_from(self.selected_day - 1)
            .ok()
            .and_then(|day| self.get(day))
            .and_then(|item| item.inner.as_ref())
            .map(ToString::to_string)
            .unwrap_or_default()
    }

    qproperty!(
        "part1",
        Read = get_part1,
        Write = set_part1,
        Notify = part1_changed
    );

    pub fn get_part1(&self) -> bool {
        matches!(self.selected_part, Some(Part::First))
    }

    pub fn set_part1(&mut self, value: bool) {
        match (self.selected_part, value) {
            (Some(Part::First), true) => (),
            (_, true) => {
                self.selected_part = Some(Part::First);
                self.part1_changed();
                self.part2_changed();
                self.clear();
            }
            (Some(Part::First), false) => {
                self.selected_part = None;
                self.part1_changed();
                self.part2_changed();
                self.clear();
            }
            (_, false) => (),
        }
    }

    #[qsignal]
    pub fn part1_changed(&mut self);

    qproperty!(
        "part2",
        Read = get_part2,
        Write = set_part2,
        Notify = part2_changed
    );

    pub fn get_part2(&self) -> bool {
        matches!(self.selected_part, Some(Part::Second))
    }

    pub fn set_part2(&mut self, value: bool) {
        match (self.selected_part, value) {
            (Some(Part::Second), true) => (),
            (_, true) => {
                self.selected_part = Some(Part::Second);
                self.part2_changed();
                self.part1_changed();
                self.clear();
            }
            (Some(Part::Second), false) => {
                self.selected_part = None;
                self.part2_changed();
                self.part1_changed();
                self.clear();
            }
            (_, false) => (),
        }
    }

    #[qsignal]
    pub fn part2_changed(&mut self);

    qproperty!(
        "input",
        Read = get_input,
        Write = set_input,
        Notify = input_changed
    );

    pub fn get_input(&self) -> String {
        self.input.clone()
    }

    pub fn set_input(&mut self, value: String) {
        self.input = value;
        self.input_changed();
    }

    #[qsignal]
    pub fn input_changed(&mut self);

    qproperty!("output", Read = get_output, Notify = output_changed);

    pub fn get_output(&self) -> String {
        self.output.clone()
    }

    #[qsignal]
    pub fn output_changed(&mut self);

    #[qslot]
    pub fn solve(&mut self) {
        let (Some(day), Some(part)) = (
            usize::try_from(self.selected_day - 1)
                .ok()
                .and_then(|day| self.get(day))
                .and_then(|item| item.inner.clone()),
            self.selected_part,
        ) else {
            return;
        };

        let output = match part {
            Part::First => day.part_1(&self.input),
            Part::Second => day.part_2(&self.input),
        };

        self.output = output.unwrap_or_else(|err| format!("{day}: {err}"));
        self.output_changed();
    }

    fn clear(&mut self) {
        self.input.clear();
        self.output.clear();
        self.input_changed();
        self.output_changed();
    }

    pub fn len(&self) -> usize {
        self.days.len()
    }

    pub fn get(&self, index: usize) -> Option<&DayItem> {
        self.days.get(index)
    }
}

fn main() {
    QApp::new()
        .register::<Backend>()
        .load_qml(include_bytes!("Main.qml"))
        .run();
}

#[cfg(test)]
mod tests {
    use super::Backend;

    #[test]
    fn selecting_day_clears_input_and_output() {
        let mut backend = Backend::default();
        backend.set_input("123\n456".into());
        backend.output = "789".into();

        backend.set_day(2);

        assert!(backend.get_input().is_empty());
        assert!(backend.get_output().is_empty());
    }

    #[test]
    fn selecting_part_clears_input_and_output() {
        let mut backend = Backend::default();
        backend.set_input("123\n456".into());
        backend.output = "789".into();

        backend.set_part2(true);

        assert!(!backend.get_part1());
        assert!(backend.get_part2());
        assert!(backend.get_input().is_empty());
        assert!(backend.get_output().is_empty());
    }
}
