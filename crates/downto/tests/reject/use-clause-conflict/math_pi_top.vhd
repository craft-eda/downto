library ieee;
use ieee.math_real.all;
use work.nco_consts.all;

entity nco_table is
  generic (ENTRIES : positive := 64; AMPLITUDE : positive := 2047);
  port (
    clk   : in  bit;
    phase : in  natural range 0 to ENTRIES - 1;
    value : out integer range -AMPLITUDE to AMPLITUDE
  );
end entity nco_table;

architecture rtl of nco_table is
  type table_t is array (0 to ENTRIES - 1) of integer range -AMPLITUDE to AMPLITUDE;

  function build return table_t is
    variable t : table_t;
  begin
    for i in t'range loop
      t(i) := integer(real(AMPLITUDE) * sin(2.0 * MATH_PI * real(i) / real(ENTRIES)));
    end loop;
    return t;
  end function;

  constant TABLE : table_t := build;
begin
  assert PHASE_BITS >= 6 severity failure;
  process (clk) is
  begin
    if clk'event and clk = '1' then
      value <= TABLE(phase);
    end if;
  end process;
end architecture rtl;
