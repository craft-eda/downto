library ieee;
use ieee.std_logic_1164.all;

entity char_logger is
  port (
    clk   : in std_ulogic;
    valid : in std_ulogic;
    char  : in character
  );
end entity char_logger;

architecture sim of char_logger is
begin
  collect : process (clk) is
    variable text : string;
    variable fill : natural := 0;
  begin
    if rising_edge(clk) and valid = '1' then
      fill := fill + 1;
      text(fill) := char;
      if char = LF or fill = text'length then
        report text(1 to fill) severity note;
        fill := 0;
      end if;
    end if;
  end process collect;
end architecture sim;
