library ieee;
use ieee.std_logic_1164.all;
use ieee.numeric_std.all;

entity offset_adder is
  port (
    clk    : in  std_ulogic;
    level  : in  unsigned(7 downto 0);
    offset : in  signed(7 downto 0);
    result : out signed(8 downto 0)
  );
end entity offset_adder;

architecture rtl of offset_adder is
begin
  add : process (clk) is
  begin
    if rising_edge(clk) then
      result <= level + offset;
    end if;
  end process add;
end architecture rtl;

-- The level is a raw ADC code; offset is a signed trim value from the
-- calibration table. The sum must keep the sign of the trimmed result.
-- Keep the adder registered so it can run at the sample clock.
