library ieee;
use ieee.std_logic_1164.all;

entity bcd_digit is
  port (
    clk    : in  std_ulogic;
    binary : in  natural range 0 to 99;
    tens   : out natural range 0 to 9;
    ones   : out natural range 0 to 9
  );
end entity bcd_digit;

architecture rtl of bcd_digit is
  function split_tens(n : natural) return natural is
    constant BASE : positive := 10;
  begin
    return n / BASE;
  end function;
begin
  convert : process (clk) is
    variable t : natural range 0 to 9;
  begin
    if rising_edge(clk) then
      t := split_tens(binary);
      tens <= t;
      ones <= binary - t * BASE;
    end if;
  end process convert;
end architecture rtl;
