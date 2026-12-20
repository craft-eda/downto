library ieee;
use ieee.std_logic_1164.all;

entity line_encoder is
  port (
    clk  : in  std_ulogic;
    din  : in  std_ulogic;
    dout : out std_ulogic
  );
end entity line_encoder;

library ieee;
use ieee.std_logic_1164.all;

entity line_checker is
  port (
    clk  : in  std_ulogic;
    din  : in  std_ulogic;
    dout : out std_ulogic
  );
end entity line_checker;

library ieee;
use ieee.std_logic_1164.all;

architecture rtl of line_encoder is
  signal sym : std_ulogic;
begin
  check : entity work.line_checker
    port map (clk => clk, din => din, dout => sym);
  dout <= sym;
end architecture rtl;

library ieee;
use ieee.std_logic_1164.all;

architecture rtl of line_checker is
  signal coded : std_ulogic;
  signal flag  : std_ulogic := '0';
begin
  enc : entity work.line_encoder port map (clk => clk, din => din, dout => coded);
  watch : process (clk) is
  begin
    if rising_edge(clk) then
      flag <= coded xor din;
    end if;
  end process watch;
  dout <= coded xor flag;
end architecture rtl;
