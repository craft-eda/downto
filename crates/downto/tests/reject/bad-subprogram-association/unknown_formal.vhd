library ieee;
use ieee.std_logic_1164.all;
use ieee.numeric_std.all;

package scale_pkg is
  function scale(sample : signed; shift : natural := 0; saturate : boolean := true) return signed;
end package scale_pkg;

package body scale_pkg is
  function scale(sample : signed; shift : natural := 0; saturate : boolean := true) return signed is
    variable r : signed(sample'range) := shift_right(sample, shift);
  begin
    if saturate and r = 0 and sample < 0 then
      r := to_signed(-1, r'length);
    end if;
    return r;
  end function;
end package body scale_pkg;

library ieee;
use ieee.std_logic_1164.all;
use ieee.numeric_std.all;
use work.scale_pkg.all;

entity attenuator is
  port (din : in signed(15 downto 0); dout : out signed(15 downto 0));
end entity attenuator;

architecture rtl of attenuator is
begin
  dout <= scale(din, shift => 3, round => true);
end architecture rtl;
