-- Polyphase decimating FIR. The input commutator writes each sample into one
-- of DECIM branch delay lines; every DECIM-th input the branches are
-- multiplied by their sub-filters and summed into one output sample.
library ieee;
use ieee.std_logic_1164.all;
use ieee.numeric_std.all;
library dsp_lib;
use dsp_lib.fir_arith_pkg.all;

entity fir_polyphase is
  generic (
    DECIM     : positive := 4;
    COEFFS    : integer_vector := (1, 2, 3, 4, 4, 3, 2, 1);
    IN_WIDTH  : positive := 12;
    OUT_WIDTH : positive := 12;
    SHIFT     : natural := 13
  );
  port (
    clk       : in  std_ulogic;
    rst       : in  std_ulogic;
    in_valid  : in  std_ulogic;
    in_data   : in  signed(IN_WIDTH - 1 downto 0);
    out_valid : out std_ulogic;
    out_data  : out signed(OUT_WIDTH - 1 downto 0)
  );
end entity fir_polyphase;

architecture rtl of fir_polyphase is
  constant PHASE_TAPS : positive := (COEFFS'length + DECIM - 1) / DECIM;
  type branch_t is array (0 to PHASE_TAPS - 1) of integer;
  type branch_array is array (0 to DECIM - 1) of branch_t;
  type sub_filters is array (0 to DECIM - 1) of branch_t;

  -- Coefficient h(p * DECIM + k) for branch k, tap p; zero past the end.
  function split return sub_filters is
    alias h : integer_vector(0 to COEFFS'length - 1) is COEFFS;
    variable s : sub_filters := (others => (others => 0));
  begin
    for k in s'range loop
      for p in branch_t'range loop
        if p * DECIM + k <= h'high then
          s(k)(p) := h(p * DECIM + k);
        end if;
      end loop;
    end loop;
    return s;
  end function split;

  constant SUBS : sub_filters := split;
  signal branches : branch_array := (others => (others => 0));
  signal phase    : natural range 0 to DECIM - 1 := 0;
begin
  commutate : process (clk) is
    variable b      : branch_array;
    variable target : natural range 0 to DECIM - 1;
    variable acc    : integer;
  begin
    if rising_edge(clk) then
      out_valid <= '0';
      if rst = '1' then
        branches <= (others => (others => 0));
        phase    <= 0;
      elsif in_valid = '1' then
        b      := branches;
        target := 0 when phase = 0 else DECIM - phase;
        b(target) := to_integer(in_data) & b(target)(0 to PHASE_TAPS - 2) when PHASE_TAPS > 1
                     else (0 => to_integer(in_data));
        branches <= b;
        if phase = 0 then
          acc := 0;
          for k in b'range loop
            for p in branch_t'range loop
              acc := acc + SUBS(k)(p) * b(k)(p);
            end loop;
          end loop;
          out_data  <= to_signed(clamp(round_shift(acc, SHIFT), OUT_WIDTH), OUT_WIDTH);
          out_valid <= '1';
        end if;
        phase <= (phase + 1) mod DECIM;
      end if;
    end if;
  end process commutate;
end architecture rtl;
