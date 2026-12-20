library ieee;
use ieee.std_logic_1164.all;
use ieee.numeric_std.all;

entity zero_flag is
  generic (WIDTH : positive := 32);
  port (
    value : in  unsigned(WIDTH - 1 downto 0);
    zero  : out std_ulogic;
    neg   : out std_ulogic
  );
end entity zero_flag;

architecture rtl of zero_flag is
begin
  flag : process (to_integer(value)) is
  begin
    if value = 0 then
      zero <= '1';
    else
      zero <= '0';
    end if;
    neg <= value(WIDTH - 1);
  end process flag;
end architecture rtl;
