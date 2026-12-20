-- Drives the TAP through instruction and data scans: IDCODE with a pause
-- in the middle, BYPASS, SAMPLE and the user register, plus the reset
-- paths. Also checks the transition function on every state.
library ieee;
use ieee.std_logic_1164.all;
library jtag_lib;
use jtag_lib.jtag_pkg.all;

entity jtag_tb is
  generic (
    TCK_HALF   : time := 50 ns;
    USER_WIDTH : positive := 16
  );
end entity jtag_tb;

architecture sim of jtag_tb is
  constant ID : std_ulogic_vector(31 downto 0) := x"4BA0_0477";

  signal tck     : std_ulogic := '0';
  signal tms     : std_ulogic := '1';
  signal tdi     : std_ulogic := '0';
  signal trst_n  : std_ulogic := '0';
  signal tdo     : std_logic;
  signal pins    : std_ulogic_vector(7 downto 0) := x"C3";
  signal status  : std_ulogic_vector(USER_WIDTH - 1 downto 0);
  signal control : std_ulogic_vector(USER_WIDTH - 1 downto 0);
  signal state   : tap_state_t;

  -- One TCK cycle; TDO is sampled just before the rising edge.
  procedure tick(signal   clk     : out std_ulogic;
                 signal   mode    : out std_ulogic;
                 signal   data    : out std_ulogic;
                 signal   serial  : in  std_logic;
                 constant tms_v   : in  std_ulogic;
                 constant tdi_v   : in  std_ulogic;
                 variable tdo_v   : out std_ulogic) is
  begin
    mode <= tms_v;
    data <= tdi_v;
    wait for TCK_HALF;
    tdo_v := to_x01(serial);
    clk <= '1';
    wait for TCK_HALF;
    clk <= '0';
  end procedure tick;

  function to_bit_value(b : boolean) return std_ulogic is
  begin
    if b then
      return '1';
    end if;
    return '0';
  end function to_bit_value;

  function pattern(width : positive; seed : natural) return std_ulogic_vector is
    variable result : std_ulogic_vector(width - 1 downto 0);
  begin
    for i in result'range loop
      result(i) := '1' when (i * 7 + seed) mod 3 = 0 else '0';
    end loop;
    return result;
  end function pattern;
begin
  status <= pattern(USER_WIDTH, 1);

  dut : entity jtag_lib.jtag_tap
    generic map (IDCODE => ID, USER_WIDTH => USER_WIDTH)
    port map (tck => tck, tms => tms, tdi => tdi, trst_n => trst_n, tdo => tdo,
              pins => pins, status => status, control => control, state => state);

  -- From any state, five cycles with TMS high reach Test-Logic-Reset.
  transition_check : process is
    variable s : tap_state_t;
  begin
    for start in tap_state_t loop
      s := start;
      for i in 1 to 5 loop
        s := next_state(s, '1');
      end loop;
      assert s = TEST_LOGIC_RESET
        report "five ones from " & tap_state_t'image(start) & " end in " & tap_state_t'image(s)
        severity failure;
    end loop;
    assert next_state(UPDATE_IR, '1') = SELECT_DR severity failure;
    assert next_state(EXIT2_IR, '0') = SHIFT_IR severity failure;
    assert next_state(tap_state_t'pred(SELECT_IR), '0') = RUN_TEST_IDLE severity failure;
    wait;
  end process transition_check;

  scan : process is
    variable out_bit : std_ulogic;
    variable dummy   : std_ulogic;

    procedure clock(constant tms_v : in std_ulogic; constant tdi_v : in std_ulogic := '0') is
    begin
      tick(tck, tms, tdi, tdo, tms_v, tdi_v, dummy);
    end procedure clock;

    -- From Run-Test/Idle: scan in, LSB first, return to Run-Test/Idle.
    procedure scan_ir(constant code : in instruction_t; variable captured : out instruction_t) is
    begin
      clock('1');  -- Select-DR
      clock('1');  -- Select-IR
      clock('0');  -- Capture-IR
      clock('0');  -- Shift-IR
      for i in 0 to IR_WIDTH - 1 loop
        tick(tck, tms, tdi, tdo, to_bit_value(i = IR_WIDTH - 1), code(i), out_bit);
        captured(i) := out_bit;
      end loop;
      clock('1');  -- Update-IR
      clock('0');  -- Run-Test/Idle
    end procedure scan_ir;

    procedure scan_dr(constant data_in  : in  std_ulogic_vector;
                      variable data_out : out std_ulogic_vector;
                      constant pause_at : in  natural := 0) is
      alias din  : std_ulogic_vector(0 to data_in'length - 1) is data_in;
      variable result : std_ulogic_vector(0 to data_in'length - 1);
      variable last   : boolean;
    begin
      clock('1');  -- Select-DR
      clock('0');  -- Capture-DR
      clock('0');  -- Shift-DR
      for i in din'range loop
        last := i = din'high or i + 1 = pause_at;
        tick(tck, tms, tdi, tdo, to_bit_value(last), din(i), out_bit);
        result(i) := out_bit;
        if i + 1 = pause_at then
          clock('0');  -- Pause-DR
          clock('0');
          clock('1');  -- Exit2-DR
          clock('0');  -- Shift-DR
        end if;
      end loop;
      clock('1');  -- Update-DR
      clock('0');  -- Run-Test/Idle
      data_out := result;
    end procedure scan_dr;

    function reversed(v : std_ulogic_vector) return std_ulogic_vector is
      variable result : std_ulogic_vector(v'reverse_range);
    begin
      for i in v'range loop
        result(i) := v(i);
      end loop;
      return result;
    end function reversed;

    variable ir_out   : instruction_t;
    variable id_out   : std_ulogic_vector(0 to 31);
    variable byp_out  : std_ulogic_vector(0 to 7);
    variable pin_out  : std_ulogic_vector(0 to 7);
    variable user_out : std_ulogic_vector(0 to USER_WIDTH - 1);
    variable shifted  : std_ulogic_vector(USER_WIDTH - 1 downto 0);
  begin
    wait for 3 * TCK_HALF;
    trst_n <= '1';
    clock('0');
    assert state = RUN_TEST_IDLE report "not idle after reset" severity failure;

    -- IDCODE is selected by reset; pause halfway through the scan.
    scan_dr((0 to 31 => '0'), id_out, pause_at => 16);
    assert reversed(id_out) = ID
      report "IDCODE " & to_hstring(reversed(id_out)) severity failure;

    -- Capturing the instruction register yields the fixed pattern.
    scan_ir(I_BYPASS, ir_out);
    assert ir_out = IR_CAPTURE report "IR capture " & to_string(ir_out) severity failure;
    scan_dr("10110011", byp_out);
    assert byp_out = "01011001" report "bypass gave " & to_string(byp_out) severity failure;

    scan_ir(I_SAMPLE, ir_out);
    scan_dr(x"00", pin_out);
    assert reversed(pin_out) = pins report "sampled " & to_string(pin_out) severity failure;

    scan_ir(I_USER, ir_out);
    shifted := pattern(USER_WIDTH, 2);
    scan_dr(reversed(shifted), user_out);
    assert reversed(user_out) = status
      report "user capture " & to_hstring(reversed(user_out)) severity failure;
    assert control = shifted report "control " & to_hstring(control) severity failure;

    -- An unknown instruction behaves as BYPASS.
    scan_ir("0110", ir_out);
    scan_dr("1111", byp_out(0 to 3));
    assert byp_out(0 to 3) = "0111" report "unknown instruction is not bypass" severity failure;

    -- Five TMS ones reset the TAP and reselect IDCODE without TRST.
    for i in 1 to 5 loop
      clock('1');
    end loop;
    assert state = TEST_LOGIC_RESET report "TMS reset failed" severity failure;
    clock('0');
    scan_dr((0 to 31 => '1'), id_out);
    assert reversed(id_out) = ID report "IDCODE after TMS reset" severity failure;
    assert control = shifted report "TMS reset must not clear the control word" severity failure;

    -- TRST clears the control word asynchronously.
    trst_n <= '0';
    wait for 1 ns;
    assert state = TEST_LOGIC_RESET and control = (control'range => '0')
      report "TRST did not reset" severity failure;
    report "jtag_tap: PASS";
    std.env.finish;
  end process scan;
end architecture sim;
