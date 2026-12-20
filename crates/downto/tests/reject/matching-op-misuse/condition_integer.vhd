library ieee;
use ieee.std_logic_1164.all;

entity credit_gate is
  port (
    clk     : in  std_ulogic;
    request : in  std_ulogic;
    refill  : in  std_ulogic;
    grant   : out std_ulogic
  );
end entity credit_gate;

architecture rtl of credit_gate is
  signal credits : natural range 0 to 7 := 7;
begin
  arbitrate : process (clk) is
  begin
    if rising_edge(clk) then
      grant <= '0';
      if refill then
        credits <= 7;
      elsif request and credits then
        credits <= credits - 1;
        grant <= '1';
      end if;
    end if;
  end process arbitrate;
end architecture rtl;
