-- One Direct Form I biquad section with registered output and a run mode:
-- bypass passes samples unchanged, hold freezes the state and output.
library ieee;
use ieee.std_logic_1164.all;
use ieee.numeric_std.all;
library audio_lib;
use audio_lib.biquad_pkg.all;

entity biquad_section is
  generic (COEF : coef_t := PASS_THROUGH);
  port (
    clk       : in  std_ulogic;
    rst       : in  std_ulogic;
    mode      : in  run_mode;
    in_valid  : in  std_ulogic;
    in_data   : in  signed(DATA_BITS - 1 downto 0);
    out_valid : out std_ulogic;
    out_data  : out signed(DATA_BITS - 1 downto 0)
  );
end entity biquad_section;

architecture rtl of biquad_section is
  type state_t is record
    x1, x2, y1, y2 : integer;
  end record state_t;
  constant CLEAR : state_t := (others => 0);
  signal state : state_t := CLEAR;
begin
  step : process (clk) is
    variable s : state_t;
    variable y : integer;
    variable advance : boolean;
  begin
    if rising_edge(clk) then
      out_valid <= '0';
      if rst = '1' then
        state <= CLEAR;
      elsif in_valid = '1' then
        s := state;
        with mode select advance :=
          true  when filtering,
          false when bypass | hold;
        if advance then
          df1_step(COEF, to_integer(in_data), s.x1, s.x2, s.y1, s.y2, y);
          state <= s;
        else
          case mode is
            when bypass => y := to_integer(in_data);
            when others => y := s.y1;
          end case;
        end if;
        out_data  <= to_signed(y, DATA_BITS);
        out_valid <= '1';
      end if;
    end if;
  end process step;
end architecture rtl;
