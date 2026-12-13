# Datum Sim: support matrix

Generated from the source by `cargo run -p datum-core --example support`; do not edit by hand. `cargo test` fails when this page no longer matches the app.

**What the words mean**
- **Verified**: a verification test (`crates/core/src/verify.rs` for blocks and models, `solve.rs` for the solvers) builds the block and checks the result against a known answer: a closed form, a conservation law or a textbook value.
- **In a verified example**: a verification test runs a worked example that uses the block and checks the example's answer; the block has no test of its own yet.
- **Unit-tested**: a test in the block's own module checks it, but no whole-model known answer yet.
- **Shipped**: in the library and run by the robustness tests (every block with random parameters must give an answer or a clear error, never a crash), but no test checks its numbers yet.
- **Validated** against measured data or an independent tool: **none yet**. Stage V of the roadmap brings published reference cases.
- **Planned**: shown dimmed in the window, with the release it is planned for.

## Summary

180 blocks in 18 groups: 136 verified, 13 in a verified example, 0 unit-tested, 31 shipped. 5 solvers, 36 worked examples, 99 verification tests.

| Group | Blocks | Verified | In a verified example | Unit-tested | Shipped |
| --- | ---: | ---: | ---: | ---: | ---: |
| Sources | 14 | 11 | 0 | 0 | 3 |
| Math | 12 | 8 | 0 | 0 | 4 |
| Continuous | 7 | 4 | 1 | 0 | 2 |
| Discontinuities | 5 | 3 | 0 | 0 | 2 |
| Discrete | 7 | 7 | 0 | 0 | 0 |
| Routing | 8 | 7 | 0 | 0 | 1 |
| Sinks | 6 | 1 | 1 | 0 | 4 |
| Lookup tables | 2 | 2 | 0 | 0 | 0 |
| Robot arm | 16 | 10 | 3 | 0 | 3 |
| Flight | 13 | 13 | 0 | 0 | 0 |
| Subsystems | 3 | 1 | 2 | 0 | 0 |
| Motors | 17 | 16 | 0 | 0 | 1 |
| Drives | 13 | 10 | 3 | 0 | 0 |
| Rotational | 11 | 9 | 1 | 0 | 1 |
| Translational | 12 | 7 | 1 | 0 | 4 |
| Electrical | 14 | 12 | 0 | 0 | 2 |
| Thermal | 9 | 7 | 0 | 0 | 2 |
| Hydraulic | 11 | 8 | 1 | 0 | 2 |

## Blocks

### Sources

| Block | Kind | Status | Checked by |
| --- | --- | --- | --- |
| Constant | `Constant` | Verified | `verify::aerodynamics_by_hand`, `verify::air_data`, `verify::algebraic_loop_is_reported` and 47 more |
| Step | `Step` | Verified | `verify::actuator_limits`, `verify::dc_motor_subsystem_matches_block`, `verify::discrete_pi_loop_difference_equations` and 15 more |
| Ramp | `Ramp` | Verified | `verify::encoder_quantises`, `verify::sensors_sample_delay_bias_noise`, `verify::waypoint_guidance` |
| Sine wave | `Sine` | Verified | `verify::electrical_parts`, `verify::python_block`, `verify::signal_backlash` and 1 more |
| Pulse | `Pulse` | Verified | `verify::electrical_parts`, `verify::fast_pulse_edges`, `verify::integrator_reset` |
| Clock | `Clock` | Verified | `verify::discrete`, `verify::discrete_integrator_methods`, `verify::discrete_pid_derivative_and_windup` and 2 more |
| From table | `Table` | Shipped |  |
| From file (CSV) | `FromFile` | Shipped |  |
| Square wave | `Square` | Verified | `verify::fast_pulse_edges`, `verify::periodic_sources` |
| Triangle wave | `Triangle` | Verified | `verify::periodic_sources` |
| Chirp (frequency sweep) | `Chirp` | Verified | `verify::periodic_sources` |
| Repeating sequence | `RepSeq` | Verified | `verify::periodic_sources` |
| Band-limited white noise | `BandNoise` | Verified | `verify::band_limited_noise`, `verify::dryden_turbulence_statistics` |
| Random noise | `Noise` | Shipped |  |

### Math

| Block | Kind | Status | Checked by |
| --- | --- | --- | --- |
| Gain | `Gain` | Verified | `verify::algebraic_loop_is_reported`, `verify::algebraic_loops_solved`, `verify::dc_link_and_inverter_current` and 11 more |
| Sum | `Sum` | Verified | `verify::algebraic_loop_is_reported`, `verify::algebraic_loops_solved`, `verify::dc_motor_subsystem_matches_block` and 6 more |
| Product | `Product` | Verified | `verify::machines_on_ports` |
| Divide | `Divide` | Shipped |  |
| Abs | `Abs` | Shipped |  |
| Sign | `Sign` | Shipped |  |
| Min / Max | `MinMax` | Shipped |  |
| Python block | `PyBlock` | Verified | `verify::python_block` |
| Cross product | `Cross` | Verified | `verify::cross_product` |
| Matrix product | `MatMul` | Verified | `verify::matrix_product` |
| Function | `Fcn` | Verified | `verify::algebraic_loops_solved`, `verify::narrow_pulse_events`, `verify::payload_grasp_and_release` and 2 more |
| Saturation | `Saturation` | Verified | `verify::static_blocks` |

### Continuous

| Block | Kind | Status | Checked by |
| --- | --- | --- | --- |
| Integrator | `Integrator` | Verified | `verify::algebraic_loops_solved`, `verify::fast_pulse_edges`, `verify::integrator_reset` and 8 more |
| Derivative | `Derivative` | In a verified example | `verify::examples_run` |
| Transfer function | `TransferFcn` | Verified | `verify::first_order_step_all_solvers`, `verify::pi_loop_closed_form` |
| Zero-pole-gain | `ZPK` | Shipped |  |
| State space | `StateSpace` | Shipped |  |
| PID controller | `PID` | Verified | `verify::dc_motor_subsystem_matches_block`, `verify::pi_loop_closed_form`, `verify::proportional_loop` |
| Transport delay | `Delay` | Verified | `verify::transport_delay` |

### Discontinuities

| Block | Kind | Status | Checked by |
| --- | --- | --- | --- |
| Dead zone | `DeadZone` | Verified | `verify::static_blocks` |
| Rate limiter | `RateLimiter` | Shipped |  |
| Relay | `Relay` | Verified | `verify::narrow_pulse_events` |
| Backlash | `Backlash` | Verified | `verify::block_kinds_unique`, `verify::old_rotational_backlash_opens`, `verify::signal_backlash` |
| Quantiser | `Quantizer` | Shipped |  |

### Discrete

| Block | Kind | Status | Checked by |
| --- | --- | --- | --- |
| Zero-order hold | `ZOH` | Verified | `verify::discrete`, `verify::sample_time_rates` |
| Unit delay | `UnitDelay` | Verified | `verify::discrete` |
| Discrete transfer function | `DiscreteTF` | Verified | `verify::discrete_pi_loop_difference_equations`, `verify::discrete_tf_and_ss_step`, `verify::sample_time_rates` |
| Discrete state space | `DiscreteSS` | Verified | `verify::discrete_tf_and_ss_step` |
| Discrete integrator | `DiscreteIntegrator` | Verified | `verify::discrete_integrator_methods`, `verify::integrator_reset` |
| Discrete PID | `DiscretePID` | Verified | `verify::discrete_pi_loop_difference_equations`, `verify::discrete_pid_derivative_and_windup` |
| Rate transition | `RateTransition` | Verified | `verify::rate_transition` |

### Routing

| Block | Kind | Status | Checked by |
| --- | --- | --- | --- |
| Mux | `Mux` | Verified | `verify::payload_grasp_and_release`, `verify::sensors_sample_delay_bias_noise`, `verify::static_blocks` and 1 more |
| Demux | `Demux` | Verified | `verify::srm_torque_and_energy`, `verify::static_blocks` |
| Switch | `Switch` | Shipped |  |
| Selector | `Selector` | Verified | `verify::static_blocks` |
| Goto | `Goto` | Verified | `verify::bus_picks_by_name`, `verify::goto_from` |
| From | `From` | Verified | `verify::bus_picks_by_name`, `verify::goto_from` |
| Bus Creator | `BusCreator` | Verified | `verify::bus_picks_by_name` |
| Bus Selector | `BusSelector` | Verified | `verify::bus_picks_by_name` |

### Sinks

| Block | Kind | Status | Checked by |
| --- | --- | --- | --- |
| Terminator | `Terminator` | Shipped |  |
| Scope | `Scope` | Verified | `verify::actuator_limits`, `verify::aerodynamics_by_hand`, `verify::air_data` and 66 more |
| XY graph | `XY` | In a verified example | `verify::mission_example` |
| Display | `Display` | Shipped |  |
| To file (CSV) | `ToFile` | Shipped |  |
| To Datum Plot | `ToPlot` | Shipped |  |

### Lookup tables

| Block | Kind | Status | Checked by |
| --- | --- | --- | --- |
| 1-D lookup table | `Lookup1D` | Verified | `verify::static_blocks` |
| 2-D lookup table | `Lookup2D` | Verified | `verify::lookup_2d` |

### Robot arm

| Block | Kind | Status | Checked by |
| --- | --- | --- | --- |
| Robot arm, two links | `RobotArm2` | In a verified example | `verify::examples_run`, `verify::robot_arm_tracks` |
| Robot arm, any joints | `RobotArm` | Verified | `verify::arm_controllers_and_motors`, `verify::robot_arm_n_block`, `verify::robot_view_frames` and 1 more |
| Arm controller (any arm) | `ArmControllerN` | Verified | `verify::arm_controllers_and_motors` |
| Gravity torques | `ArmGravity` | Shipped |  |
| Inverse dynamics | `ArmInvDyn` | Shipped |  |
| Payload and table | `Payload` | Verified | `verify::payload_grasp_and_release` |
| Task scheduler | `TaskScheduler` | Verified | `verify::task_scheduler` |
| Joint motors | `JointDrive` | Verified | `verify::arm_controllers_and_motors` |
| Joint trajectory | `ArmTrajectory` | Verified | `verify::arm_controllers_and_motors` |
| Arm controller | `ArmController` | In a verified example | `verify::robot_arm_tracks` |
| Inverse kinematics | `ArmIK` | Shipped |  |
| Inverse kinematics (any arm) | `ArmIKN` | Verified | `verify::tool_path_ik` |
| Tool path | `ToolPath` | Verified | `verify::tool_path_ik` |
| 3D view | `RobotView` | Verified | `verify::robot_view_frames` |
| Arm view | `ArmView` | In a verified example | `verify::robot_arm_tracks` |
| Joint flange | `JointFlange` | Verified | `verify::machines_on_ports` |

### Flight

| Block | Kind | Status | Checked by |
| --- | --- | --- | --- |
| Rigid body, six degrees of freedom | `RigidBody6DOF` | Verified | `verify::lookup_2d`, `verify::trainer_glide` |
| Standard atmosphere | `Atmosphere` | Verified | `verify::standard_atmosphere` |
| Gravity | `Gravity` | Verified | `verify::gravity_with_height`, `verify::lookup_2d`, `verify::trainer_glide` |
| Air data | `AirData` | Verified | `verify::air_data`, `verify::trainer_glide` |
| Aerodynamics | `Aerodynamics` | Verified | `verify::aerodynamics_by_hand`, `verify::trainer_glide` |
| Propeller and engine | `Propeller` | Verified | `verify::propeller_steady` |
| Actuator | `Actuator` | Verified | `verify::actuator_limits` |
| Wind and turbulence | `Wind` | Verified | `verify::dryden_turbulence_statistics`, `verify::wind_gust_and_steady` |
| IMU and attitude | `IMU` | Verified | `verify::sensors_sample_delay_bias_noise` |
| GPS | `GPS` | Verified | `verify::sensors_sample_delay_bias_noise` |
| Air data sensor | `AirDataSensor` | Verified | `verify::sensors_sample_delay_bias_noise` |
| Waypoint guidance | `Waypoints` | Verified | `verify::waypoint_guidance` |
| Aircraft 3D view | `AircraftView` | Verified | `verify::aircraft_view_frames` |

### Subsystems

| Block | Kind | Status | Checked by |
| --- | --- | --- | --- |
| Subsystem | `Subsystem` | Verified | `verify::my_blocks_copy_a_subsystem` |
| In | `Inport` | In a verified example | `verify::aircraft_view_frames`, `verify::autopilot_example`, `verify::dc_motor_subsystem_matches_block` and 2 more |
| Out | `Outport` | In a verified example | `verify::aircraft_view_frames`, `verify::autopilot_example`, `verify::dc_motor_subsystem_matches_block` and 2 more |

### Motors

| Block | Kind | Status | Checked by |
| --- | --- | --- | --- |
| DC motor | `DCMotor` | Verified | `verify::dc_motor_subsystem_matches_block`, `verify::machines_on_ports` |
| PMSM (d–q) | `PMSM` | Verified | `verify::machines_on_ports`, `verify::pmsm_three_phase_matches_dq` |
| DC motor, separately excited | `DCSepEx` | Verified | `verify::dc_machines_steady_state`, `verify::power_balance_dc_machines` |
| DC motor, shunt | `DCShunt` | Shipped |  |
| DC motor, series | `DCSeries` | Verified | `verify::dc_machines_steady_state` |
| DC motor, compound | `DCCompound` | Verified | `verify::dc_machines_steady_state` |
| Induction motor, squirrel-cage | `InductionSC` | Verified | `verify::induction_saturation_and_iron_loss`, `verify::induction_torque_matches_equivalent_circuit`, `verify::power_balance_ac_machines` |
| Induction motor, double-cage | `InductionDC` | Verified | `verify::induction_torque_matches_equivalent_circuit`, `verify::power_balance_ac_machines` |
| Induction motor, wound-rotor | `InductionWR` | Verified | `verify::induction_torque_matches_equivalent_circuit`, `verify::power_balance_ac_machines` |
| PMSM, three-phase | `PMSM3` | Verified | `verify::dc_link_and_inverter_current`, `verify::pmsm_three_phase_matches_dq`, `verify::power_balance_ac_machines` |
| Synchronous reluctance motor | `SynRM` | Verified | `verify::power_balance_ac_machines` |
| Synchronous motor, wound field | `SyncField` | Verified | `verify::synchronous_motor_holds_synchronism` |
| BLDC motor | `BLDC` | Verified | `verify::bldc_no_load_speed`, `verify::power_balance_dc_machines` |
| Stepper motor, hybrid | `Stepper` | Verified | `verify::stepper_full_step` |
| Switched reluctance motor | `SRM` | Verified | `verify::srm_torque_and_energy` |
| DC motor (physical) | `DCMachine` | Verified | `verify::machines_on_ports` |
| PMSM d–q (physical) | `PMSMdq` | Verified | `verify::machines_on_ports` |

### Drives

| Block | Kind | Status | Checked by |
| --- | --- | --- | --- |
| Three-phase source | `ThreePhase` | Verified | `verify::dc_link_and_inverter_current`, `verify::induction_saturation_and_iron_loss`, `verify::induction_torque_matches_equivalent_circuit` and 4 more |
| Inverter, three-phase | `Inverter` | Verified | `verify::dc_link_and_inverter_current`, `verify::inverter_average_and_switched`, `verify::svpwm_and_dead_time` |
| PWM | `PWM` | In a verified example | `verify::examples_run` |
| Inverter losses | `InverterLoss` | Verified | `verify::losses_and_thermal` |
| Thermal network | `ThermalNetwork` | Verified | `verify::losses_and_thermal` |
| DC link | `DCLink` | Verified | `verify::dc_link_and_inverter_current` |
| Inverter DC current | `InverterDC` | Verified | `verify::dc_link_and_inverter_current` |
| Current sensor | `Sensor` | Verified | `verify::sensor` |
| abc → αβ | `Clarke` | In a verified example | `verify::examples_run` |
| αβ → abc | `InvClarke` | Verified | `verify::pmsm_three_phase_matches_dq`, `verify::power_balance_ac_machines` |
| αβ → dq | `Park` | In a verified example | `verify::examples_run` |
| dq → αβ | `InvPark` | Verified | `verify::pmsm_three_phase_matches_dq`, `verify::power_balance_ac_machines` |
| Encoder | `Encoder` | Verified | `verify::encoder_quantises` |

### Rotational

| Block | Kind | Status | Checked by |
| --- | --- | --- | --- |
| Inertia | `RotInertia` | Verified | `verify::machines_on_ports`, `verify::rotational_parts`, `verify::translational_parts` |
| Torsion spring | `RotSpring` | Verified | `verify::rotational_parts` |
| Rotational damper | `RotDamper` | In a verified example | `verify::examples_run`, `verify::physical_errors` |
| Rotational friction | `RotFriction` | Verified | `verify::rotational_parts` |
| Rotational backlash | `RotBacklash` | Verified | `verify::old_rotational_backlash_opens` |
| Gear | `Gear` | Verified | `verify::machines_on_ports`, `verify::rotational_parts` |
| Fixed flange | `RotFixed` | Shipped |  |
| Torque source | `TorqueSource` | Verified | `verify::machines_on_ports`, `verify::rotational_parts`, `verify::translational_parts` |
| Speed source | `SpeedSource` | Verified | `verify::hydraulic_parts`, `verify::physical_errors` |
| Speed and angle sensor | `RotSensor` | Verified | `verify::machines_on_ports`, `verify::rotational_parts` |
| Torque sensor | `TorqueSensor` | Verified | `verify::hydraulic_parts` |

### Translational

| Block | Kind | Status | Checked by |
| --- | --- | --- | --- |
| Mass | `Mass` | Verified | `verify::hydraulic_parts`, `verify::translational_parts` |
| Spring | `TransSpring` | Verified | `verify::translational_parts` |
| Damper | `TransDamper` | Verified | `verify::hydraulic_parts`, `verify::translational_parts` |
| Friction | `TransFriction` | Shipped |  |
| Hard stop | `HardStop` | Verified | `verify::translational_parts` |
| Fixed point | `TransFixed` | Shipped |  |
| Force source | `ForceSource` | In a verified example | `verify::starters_run` |
| Velocity source | `VelocitySource` | Shipped |  |
| Velocity and position sensor | `PosSensor` | Verified | `verify::hydraulic_parts`, `verify::translational_parts` |
| Force sensor | `ForceSensor` | Shipped |  |
| Rack and pinion | `RackPinion` | Verified | `verify::translational_parts` |
| Lead screw | `LeadScrew` | Verified | `verify::translational_parts` |

### Electrical

| Block | Kind | Status | Checked by |
| --- | --- | --- | --- |
| Resistor | `Resistor` | Verified | `verify::electrical_parts`, `verify::thermal_parts` |
| Capacitor | `Capacitor` | Verified | `verify::electrical_parts` |
| Inductor | `Inductor` | Verified | `verify::electrical_parts` |
| Ground | `Ground` | Verified | `verify::electrical_parts`, `verify::machines_on_ports`, `verify::thermal_parts` |
| DC voltage source | `DCVoltage` | Verified | `verify::electrical_parts`, `verify::thermal_parts` |
| Voltage source | `VoltageSource` | Verified | `verify::electrical_parts`, `verify::machines_on_ports` |
| DC current source | `DCCurrent` | Shipped |  |
| Current source | `CurrentSource` | Shipped |  |
| Switch | `IdealSwitch` | Verified | `verify::electrical_parts` |
| Diode | `Diode` | Verified | `verify::electrical_parts` |
| Ideal transformer | `Transformer` | Verified | `verify::electrical_parts` |
| Op-amp | `OpAmp` | Verified | `verify::electrical_parts` |
| Voltage sensor | `VoltageSensor` | Verified | `verify::electrical_parts` |
| Current sensor | `CurrentSensor` | Verified | `verify::electrical_parts`, `verify::machines_on_ports` |

### Thermal

| Block | Kind | Status | Checked by |
| --- | --- | --- | --- |
| Heat capacity | `HeatCapacity` | Verified | `verify::machines_on_ports`, `verify::thermal_parts` |
| Conduction | `Conduction` | Verified | `verify::thermal_parts` |
| Convection | `Convection` | Verified | `verify::thermal_parts` |
| Radiation | `Radiation` | Verified | `verify::thermal_parts` |
| Ambient | `FixedTemp` | Verified | `verify::thermal_parts` |
| Temperature source | `TempSource` | Shipped |  |
| Heat flow source | `HeatFlowSource` | Verified | `verify::thermal_parts` |
| Thermometer | `TempSensor` | Verified | `verify::machines_on_ports`, `verify::thermal_parts` |
| Heat flow sensor | `HeatFlowSensor` | Shipped |  |

### Hydraulic

| Block | Kind | Status | Checked by |
| --- | --- | --- | --- |
| Tank | `Tank` | Verified | `verify::hydraulic_parts` |
| Pump | `Pump` | Verified | `verify::hydraulic_parts` |
| Orifice | `Orifice` | Verified | `verify::hydraulic_parts` |
| Valve | `Valve` | In a verified example | `verify::examples_run` |
| Pipe | `Pipe` | Shipped |  |
| Fluid volume | `FluidVolume` | Verified | `verify::hydraulic_parts` |
| Accumulator | `Accumulator` | Shipped |  |
| Cylinder | `Cylinder` | Verified | `verify::hydraulic_parts` |
| Relief valve | `ReliefValve` | Verified | `verify::hydraulic_parts` |
| Pressure sensor | `PressureSensor` | Verified | `verify::hydraulic_parts` |
| Flow sensor | `FlowSensor` | Verified | `verify::hydraulic_parts` |

## Solvers

| Solver | Setting | Status | Checked by |
| --- | --- | --- | --- |
| Dormand–Prince 4(5), variable step | `rk45` | Verified | `verify::actuator_limits`, `verify::aircraft_view_frames`, `verify::algebraic_loop_is_reported` and 58 more |
| Rosenbrock 2(3), variable step, for stiff models | `stiff` | Verified | `verify::electrical_parts`, `verify::first_order_step_all_solvers`, `verify::hydraulic_parts` and 4 more |
| Runge–Kutta 4, fixed step | `rk4` | Verified | `verify::aerodynamics_by_hand`, `verify::air_data`, `verify::band_limited_noise` and 16 more |
| Heun, fixed step | `heun` | Verified | `verify::first_order_step_all_solvers` |
| Euler, fixed step | `euler` | Verified | `verify::first_order_step_all_solvers` |

## Worked examples

Every example is run by the tests (`verify::examples_run`).

| Example | Topic | Status | Checked by |
| --- | --- | --- | --- |
| Scripting: build, tune and compare from Python (`scripting`) | Getting started | Runs |  |
| Mass–spring–damper (`msd`) | Getting started | Verified | `verify::mass_spring_damper_closed_form`, `verify::variable_override` |
| DC motor speed control (PID) (`dcmotor`) | Motors and drives | Verified | `verify::dc_motor_subsystem_matches_block` |
| DC motor position control (`dcpos`) | Motors and drives | Verified | `verify::examples_run` |
| PMSM speed control (field-oriented) (`pmsm`) | Motors and drives | Verified | `verify::examples_run` |
| Induction motor: direct-on-line start (`imdol`) | Motors and drives | Verified | `verify::examples_run` |
| Induction motor: V/f speed control (`imvf`) | Motors and drives | Verified | `verify::examples_run` |
| PMSM: field-oriented control with an inverter (`pmsmfoc`) | Motors and drives | Verified | `verify::examples_run` |
| BLDC motor speed control (`bldc`) | Motors and drives | Verified | `verify::examples_run` |
| Synchronous motor on the grid (3.3 kV) (`syncmotor`) | Motors and drives | Verified | `verify::examples_run` |
| DC series motor: traction start (`dcseries`) | Motors and drives | Verified | `verify::examples_run` |
| Stepper motor: full steps (`stepper`) | Motors and drives | Verified | `verify::examples_run` |
| PMSM: digital drive with a DC link (`pmsmdigital`) | Motors and drives | Verified | `verify::examples_run` |
| DC motor: digital and continuous PID (`dcdigital`) | Motors and drives | Verified | `verify::examples_run` |
| Switched reluctance motor speed control (`srm`) | Motors and drives | Verified | `verify::examples_run` |
| A masked motor block, used twice (`masked`) | Getting started | Verified | `verify::examples_run` |
| Pump and tank level control (`tank`) | Getting started | Verified | `verify::examples_run` |
| Vehicle cruise control (`cruise`) | Getting started | Verified | `verify::examples_run` |
| Glide: the Datum Trainer with the engine off (`glide`) | Flight | Verified | `verify::glide_example` |
| Trimmed cruise and flight modes (`trainercruise`) | Flight | Verified | `verify::aircraft_view_frames` |
| Autopilot: climb, turn, speed and descent (`autopilot`) | Flight | Verified | `verify::aircraft_view_frames`, `verify::autopilot_example` |
| Mission: a circuit from a script (`mission`) | Flight | Verified | `verify::mission_example` |
| Robot arm: pick and place (`robotarm`) | Robotics | Verified | `verify::robot_arm_tracks` |
| Physical parts: motor, gearbox and flexible shaft (`gearbox`) | Physical parts | Verified | `verify::examples_run`, `verify::physical_errors` |
| Physical parts: DC motor from an H-bridge, with a gearbox (`hbridge`) | Physical parts | Verified | `verify::examples_run` |
| Physical parts: buck converter (`buck`) | Physical parts | Verified | `verify::examples_run` |
| Physical parts: a motor heating up (`motorheat`) | Physical parts | Verified | `verify::examples_run` |
| Physical parts: hydraulic press (`press`) | Physical parts | Verified | `verify::examples_run` |
| Physical parts: a robot joint with its motor and gearbox (`robotjoint`) | Physical parts | Verified | `verify::examples_run` |
| Pick and place: 6-joint arm (`pick6`) | Robotics | Verified | `verify::examples_run` |
| Pick and place: 7-joint arm (`pick7`) | Robotics | Verified | `verify::examples_run` |
| 6-joint arm in 3D: swinging under gravity (`arm6swing`) | Robotics | Runs |  |
| PMSM drive: inverter losses and junction temperature (`drivethermal`) | Motors and drives | Verified | `verify::examples_run` |
| Inverter harmonics: switched PWM into an induction motor (`harmonics`) | Motors and drives | Verified | `verify::examples_run` |
| Induction motor start with saturation and iron loss (`imsat`) | Motors and drives | Verified | `verify::examples_run` |
| Room thermostat (relay) (`thermostat`) | Getting started | Verified | `verify::examples_run` |

## Planned

From the register of planned features (`ui/src/features.ts`) and the library's dimmed blocks; the order and stages are in `docs/ROADMAP.md`.

| Release | Feature | What |
| --- | --- | --- |
| 0.8.5 | Studies | A table of cases with checks: run them all, see pass or fail, compare with a baseline, and save a bundle another engineer can rerun. |
| 0.8.6 | Report | A study's cases, checks and plots in one printable report. |
| 0.9.2 | Model Check | Find unconnected ports, unit clashes, rate problems and loops before a run, with a click to each. |
| 0.10.1 | FMU Import | Run another tool's FMU as a block. |
| 0.10.1 | FMU block | Run a model exported by another tool (FMI standard). |
| 0.12.1 | Logic Blocks | AND, OR, NOT, comparisons, bit operations, edge detection and counters. |
| 0.12.2 | Enabled and Triggered | Subsystems that run only when enabled or triggered, with held or reset outputs. |
| 0.12.5 | Signal Editor | Draw a test signal by hand and use it as a source. |
| 0.12.6 | Dashboard Controls | Knobs, sliders, switches, lamps and gauges on the diagram, live while the model runs. |
| 0.13.1 | State Machine | States, transitions and actions drawn as a chart. |
| 0.13.3 | Truth Table | Decisions written as a table of conditions and actions. |
| 0.14.1 | Spectrum Analyser | The spectrum of a signal while the model runs: FFT and power spectra with windows. |
| 0.14.2 | Filter Designer | Design FIR and IIR filters and place them as blocks. |
| 0.15.1 | Frequency Response from Simulation | Measure a Bode plot by exciting the running model, for models that cannot be linearised. |
| 0.15.2 | Kalman Filters | Linear, extended and unscented Kalman filters and observers as blocks. |
| 0.15.4 | Model Predictive Control | A controller that plans ahead with a model, within limits. |
| 0.15.5 | System Identification | Fit transfer functions and state-space models to measured data. |
| 0.16.1 | FMU Export | Export the model as an FMU (co-simulation) to run inside other tools. |
| 0.16.2 | MAT and HDF5 | Save results as MAT or HDF5 files, and read .mat files into model variables. |
| 0.16.3 | SSP | Systems of FMUs and their parameters, in and out (system structure and parameterisation). |
| 0.16.4 | Modelica | Modelica models through an external compiler. |
| 0.17.1 | Batteries | Cells and packs: equivalent circuits, state of charge, heat and ageing. |
| 0.17.3 | Power Grids | Three-phase sources, lines, transformers, loads, breakers and faults; grid-tied inverters, PV and wind. |
| 0.18.1 | Vehicle | Vehicles on drive cycles: drivelines, tyres, a driver model, electric and hybrid reference vehicles. |
| 0.19.1 | Multibody | 3-D bodies and joints for any mechanism, with contact and a 3D view. |
| 0.19.4 | Drone | A quadrotor drone with its controller. |
| 0.19.5 | Arc Tool Paths | Tool paths along arcs and with orientation changes. |
| 0.20.2 | Fluids and Thermal | Cooling loops, gases, pneumatics, moist air and heat exchangers. |
| 0.21.1 | Monte Carlo | Run many times with parameters drawn from distributions; spread of the results. |
| 0.21.1 | Sensitivity | Which parameters change a result most. |
| 0.21.2 | Optimise and Fit | Find parameters that meet goals, or that make the model match measured data. |
| 0.22.1 | Fast Mode | A compiled run mode for big models. |
| 0.22.2 | Model References | Use another model file as a block, and libraries linked to their source. |
| 0.22.3 | Variants | Switchable subsystems, and a comparison of two model files. |
| 0.23.1 | Custom Parts | Write a new physical part as equations. |
| 0.23.3 | Linux and macOS | Installers for Linux and macOS. |
| later | Hardware Bench | Connect the model to real controllers and sensors, with the planned Datum bench app. |
