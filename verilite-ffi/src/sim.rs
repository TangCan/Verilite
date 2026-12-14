//! Simulation handle — mirrors `verilite_app::bridge::SimHandle`.

use verilite_core::{
    Diagnostic, FlatNetlist, InstancePath, LogicVec, SignalId, SimEvent, StimulusVector,
};
use verilite_sim::{
    RebuildError, SimConfig, SimInitError, Simulator, StepError, StepOutcome, StimulusVectorStatus,
    TimeCursor,
};

pub const DEFAULT_RUN_CYCLES_MAX: u64 = 1_000_000;
pub const DEFAULT_FRAME_BUDGET: u32 = 256;

#[derive(Debug)]
pub struct SimHandle {
    sim: Simulator,
    run_cycles_max: u64,
    frame_budget: u32,
    pending_remaining: Option<u64>,
}

impl SimHandle {
    pub fn new(
        netlist: FlatNetlist,
        config: SimConfig,
        run_cycles_max: u64,
        frame_budget: u32,
    ) -> Result<Self, SimInitError> {
        Ok(Self {
            sim: Simulator::new(netlist, config)?,
            run_cycles_max,
            frame_budget,
            pending_remaining: None,
        })
    }

    pub fn with_defaults(netlist: FlatNetlist) -> Result<Self, SimInitError> {
        Self::new(
            netlist,
            SimConfig::default(),
            DEFAULT_RUN_CYCLES_MAX,
            DEFAULT_FRAME_BUDGET,
        )
    }

    pub fn step_event(&mut self) -> Result<StepOutcome, StepError> {
        self.sim.step_event()
    }

    pub fn step_delta(&mut self) -> Result<StepOutcome, StepError> {
        self.sim.step_delta()
    }

    pub fn step_cycle(&mut self) -> Result<StepOutcome, StepError> {
        self.sim.step_cycle()
    }

    pub fn run_cycles(&mut self, n: u64) -> Result<StepOutcome, StepError> {
        if n > self.run_cycles_max {
            return Err(StepError::RunCyclesLimitExceeded {
                requested: n,
                max: self.run_cycles_max,
            });
        }
        if n == 0 {
            self.pending_remaining = None;
            return Ok(StepOutcome::empty());
        }
        self.pending_remaining = Some(n);
        self.advance_run()
    }

    pub fn advance_run(&mut self) -> Result<StepOutcome, StepError> {
        let Some(remaining) = self.pending_remaining else {
            return Ok(StepOutcome::empty());
        };
        let steps = remaining.min(self.frame_budget as u64);
        let outcome = self.advance(steps)?;
        self.pending_remaining = match remaining - steps {
            0 => None,
            left => Some(left),
        };
        Ok(outcome)
    }

    pub fn pending_cycles(&self) -> Option<u64> {
        self.pending_remaining
    }

    pub fn query_signal(&self, id: SignalId) -> &LogicVec {
        self.sim.query_signal(id)
    }

    pub fn query_waveform_owned(&mut self, id: SignalId) -> Vec<(u64, LogicVec)> {
        self.sim
            .query_waveform(id)
            .changes
            .iter()
            .map(|(t, v)| (*t, v.clone()))
            .collect()
    }

    pub fn signal_of_port(&self, path: &InstancePath, slot: u8) -> Option<SignalId> {
        self.sim.signal_of_port(path, slot)
    }

    pub fn take_events(&mut self) -> Vec<SimEvent> {
        self.sim.drain_events()
    }

    pub fn take_diagnostics(&mut self) -> Vec<Diagnostic> {
        self.sim.drain_diagnostics()
    }

    pub fn run_reset_sequence(&mut self) -> Result<StepOutcome, StepError> {
        self.sim.run_reset_sequence()
    }

    pub fn load_stimulus_vector(
        &mut self,
        vector: StimulusVector,
    ) -> Result<(), verilite_sim::StimulusVectorError> {
        self.sim.load_stimulus_vector(vector)
    }

    pub fn stimulus_vector_status(&self) -> Option<StimulusVectorStatus> {
        self.sim.stimulus_vector_status()
    }

    pub fn rebuild(&mut self, netlist: FlatNetlist) -> Result<(), RebuildError> {
        self.sim.rebuild(netlist)
    }

    pub fn has_primary_clock(&self) -> bool {
        self.sim.has_primary_clock()
    }

    pub fn time(&self) -> TimeCursor {
        self.sim.time()
    }

    pub fn clear_pending_run(&mut self) {
        self.pending_remaining = None;
    }

    fn advance(&mut self, steps: u64) -> Result<StepOutcome, StepError> {
        let clocked = self.sim.has_primary_clock();
        let mut merged = StepOutcome::empty();
        for _ in 0..steps {
            let step = if clocked {
                self.sim.step_cycle()
            } else {
                self.sim.step_delta()
            };
            match step {
                Ok(outcome) => {
                    merged.events.extend(outcome.events);
                    merged.diagnostics.extend(outcome.diagnostics);
                }
                Err(e) => {
                    self.pending_remaining = None;
                    return Err(e);
                }
            }
        }
        Ok(merged)
    }
}

pub fn step_error_diagnostic(e: &StepError) -> Diagnostic {
    match e {
        StepError::NoPrimaryClock | StepError::RunCyclesLimitExceeded { .. } => {
            Diagnostic::error(verilite_core::DiagCode::Other, e.to_string())
        }
        StepError::DeltaLimitExceeded { .. } => {
            Diagnostic::error(verilite_core::DiagCode::DeltaLimit, e.to_string())
        }
    }
}
