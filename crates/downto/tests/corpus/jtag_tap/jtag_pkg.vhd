-- IEEE 1149.1 test access port: controller states and transitions, and
-- the instruction codes of a small TAP.
library ieee;
use ieee.std_logic_1164.all;

package jtag_pkg is
  -- The instruction-register column mirrors the data-register column
  -- seven positions later.
  type tap_state_t is (
    TEST_LOGIC_RESET, RUN_TEST_IDLE,
    SELECT_DR, CAPTURE_DR, SHIFT_DR, EXIT1_DR, PAUSE_DR, EXIT2_DR, UPDATE_DR,
    SELECT_IR, CAPTURE_IR, SHIFT_IR, EXIT1_IR, PAUSE_IR, EXIT2_IR, UPDATE_IR);

  subtype dr_state_t is tap_state_t range SELECT_DR to UPDATE_DR;
  subtype ir_state_t is tap_state_t range SELECT_IR to UPDATE_IR;
  constant COLUMN_OFFSET : natural := tap_state_t'pos(SELECT_IR) - tap_state_t'pos(SELECT_DR);

  constant IR_WIDTH   : positive := 4;
  subtype instruction_t is std_ulogic_vector(IR_WIDTH - 1 downto 0);
  constant IR_CAPTURE : instruction_t := "0101";
  constant I_IDCODE   : instruction_t := "0001";
  constant I_USER     : instruction_t := "0010";
  constant I_SAMPLE   : instruction_t := "0011";
  constant I_BYPASS   : instruction_t := "1111";

  function next_state(state : tap_state_t; tms : std_ulogic) return tap_state_t;
  function is_dr(state : tap_state_t) return boolean;
end package jtag_pkg;

package body jtag_pkg is
  function is_dr(state : tap_state_t) return boolean is
  begin
    return state >= dr_state_t'low and state <= dr_state_t'high;
  end function is_dr;

  -- Transitions of the data-register column; the instruction-register
  -- column shares them apart from its select state.
  function next_dr(state : dr_state_t; tms : std_ulogic) return tap_state_t is
  begin
    if tms = '1' then
      case state is
        when SELECT_DR                       => return SELECT_IR;
        when CAPTURE_DR | SHIFT_DR           => return EXIT1_DR;
        when EXIT1_DR | EXIT2_DR             => return UPDATE_DR;
        when PAUSE_DR                        => return EXIT2_DR;
        when UPDATE_DR                       => return SELECT_DR;
      end case;
    else
      case state is
        when SELECT_DR                       => return CAPTURE_DR;
        when CAPTURE_DR | SHIFT_DR | EXIT2_DR => return SHIFT_DR;
        when EXIT1_DR | PAUSE_DR             => return PAUSE_DR;
        when UPDATE_DR                       => return RUN_TEST_IDLE;
      end case;
    end if;
  end function next_dr;

  function next_state(state : tap_state_t; tms : std_ulogic) return tap_state_t is
    variable mirrored : tap_state_t;
  begin
    case state is
      when TEST_LOGIC_RESET | RUN_TEST_IDLE | SELECT_IR =>
        if tms = '1' then
          if state = RUN_TEST_IDLE then
            return SELECT_DR;
          end if;
          return TEST_LOGIC_RESET;
        elsif state = SELECT_IR then
          return CAPTURE_IR;
        end if;
        return RUN_TEST_IDLE;
      when dr_state_t =>
        return next_dr(state, tms);
      when UPDATE_IR =>
        return next_dr(UPDATE_DR, tms);
      when CAPTURE_IR | SHIFT_IR | EXIT1_IR | PAUSE_IR | EXIT2_IR =>
        mirrored := next_dr(tap_state_t'val(tap_state_t'pos(state) - COLUMN_OFFSET), tms);
        if is_dr(mirrored) then
          return tap_state_t'val(tap_state_t'pos(mirrored) + COLUMN_OFFSET);
        end if;
        return mirrored;
    end case;
  end function next_state;
end package body jtag_pkg;
