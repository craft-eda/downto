library ieee;
use ieee.std_logic_1164.all;

entity delay_line is
  generic (DEPTH : positive := 6);
  port (
    clk  : in  std_ulogic;
    din  : in  std_ulogic;
    dout : out std_ulogic
  );
end entity delay_line;

architecture rtl of delay_line is
  signal taps : std_ulogic_vector;
begin
  shift : process (clk) is
  begin
    if rising_edge(clk) then
      taps <= taps(taps'high - 1 downto taps'low) & din;
    end if;
  end process shift;

  dout <= taps(taps'high);
end architecture rtl;
