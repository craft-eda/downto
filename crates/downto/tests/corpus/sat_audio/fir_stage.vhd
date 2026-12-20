library ieee;
use ieee.std_logic_1164.all;
library sat_lib;

entity fir_stage is
  generic (
    package arith is new sat_lib.sat_arith_pkg generic map (<>);
    COEFFS : real_vector := (0.25, 0.5, 0.25)
  );
  port (
    clk      : in  std_ulogic;
    rst      : in  std_ulogic;
    in_valid : in  std_ulogic;
    in_data  : in  arith.sample_t;
    out_data : out arith.sample_t
  );
end entity fir_stage;

architecture rtl of fir_stage is
  constant TAPS : positive := COEFFS'length;
  alias norm_coeffs : real_vector(0 to TAPS - 1) is COEFFS;

  package taps_line is new sat_lib.delay_line_pkg
    generic map (element_t => arith.sample_t, DEPTH => TAPS, IDLE => 0);

  type coeff_codes_t is array (0 to TAPS - 1) of arith.sample_t;

  function quantise return coeff_codes_t is
    variable r : coeff_codes_t;
  begin
    for i in r'range loop
      r(i) := arith.from_real(norm_coeffs(i));
    end loop;
    return r;
  end function;

  constant CODES : coeff_codes_t := quantise;

  alias qmul is arith.mul [arith.sample_t, arith.sample_t, arith.round_mode_t return arith.sample_t];
  alias mac is arith.accumulate [integer, arith.sample_t, arith.sample_t];
  alias add is arith.sat_add [arith.sample_t, arith.sample_t return arith.sample_t];

  signal history : taps_line.line_t := taps_line.EMPTY;
begin
  shift : process (clk) is
  begin
    if rising_edge(clk) then
      if rst = '1' then
        history <= taps_line.EMPTY;
      elsif in_valid = '1' then
        history <= taps_line.push(history, in_data);
      end if;
    end if;
  end process shift;

  sum : process (all) is
    variable acc  : integer;
    variable fast : arith.sample_t;
  begin
    acc  := 0;
    fast := 0;
    for i in 0 to TAPS - 1 loop
      mac(acc, history(i), CODES(i));
      fast := add(fast, qmul(history(i), CODES(i), arith.RTZ));
    end loop;
    out_data <= arith.sat(acc / arith.ONE);
    assert abs (fast - arith.sat(acc / arith.ONE)) <= TAPS + 1
      report "truncated path diverged" severity warning;
  end process sum;
end architecture rtl;
