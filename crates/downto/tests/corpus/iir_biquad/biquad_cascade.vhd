-- A cascade of biquad sections, one per element of SECTIONS. Each stage
-- adds one cycle of latency.
library ieee;
use ieee.std_logic_1164.all;
use ieee.numeric_std.all;
library audio_lib;
use audio_lib.biquad_pkg.all;

entity biquad_cascade is
  generic (SECTIONS : coef_array := (0 => PASS_THROUGH));
  port (
    clk       : in  std_ulogic;
    rst       : in  std_ulogic;
    mode      : in  run_mode;
    in_valid  : in  std_ulogic;
    in_data   : in  signed(DATA_BITS - 1 downto 0);
    out_valid : out std_ulogic;
    out_data  : out signed(DATA_BITS - 1 downto 0)
  );
end entity biquad_cascade;

architecture structural of biquad_cascade is
  type data_array is array (0 to SECTIONS'length) of signed(DATA_BITS - 1 downto 0);
  signal data  : data_array;
  signal valid : std_ulogic_vector(0 to SECTIONS'length);
begin
  data(0)  <= in_data;
  valid(0) <= in_valid;

  chain : for i in 0 to SECTIONS'length - 1 generate
    section : entity audio_lib.biquad_section
      generic map (COEF => SECTIONS(SECTIONS'low + i))
      port map (clk => clk, rst => rst, mode => mode,
                in_valid => valid(i), in_data => data(i),
                out_valid => valid(i + 1), out_data => data(i + 1));
  end generate chain;

  out_data  <= data(data'high);
  out_valid <= valid(valid'high);
end architecture structural;
