library ieee;
use ieee.std_logic_1164.all;

package shift_pkg is
  procedure shift_in(signal reg : inout std_ulogic_vector; bit_in : std_ulogic);
  procedure clear(variable reg : out std_ulogic_vector);
end package shift_pkg;

package body shift_pkg is
  procedure shift_in(variable reg : inout std_ulogic_vector; bit_in : std_ulogic) is
  begin
    reg := reg(reg'left - 1 downto reg'right) & bit_in;
  end procedure;

  procedure clear(variable reg : out std_ulogic_vector) is
  begin
    reg := (reg'range => '0');
  end procedure;
end package body shift_pkg;

library ieee;
use ieee.std_logic_1164.all;
use work.shift_pkg.all;

entity deserialiser is
  port (clk, din : in std_ulogic; word : out std_ulogic_vector(7 downto 0));
end entity deserialiser;

architecture rtl of deserialiser is
begin
  process (clk) is
    variable shreg : std_ulogic_vector(7 downto 0) := (others => '0');
  begin
    if rising_edge(clk) then
      shift_in(shreg, din);
      word <= shreg;
    end if;
  end process;
end architecture rtl;
