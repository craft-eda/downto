library ieee;
use ieee.std_logic_1164.all;
use work.status_regs.all;

entity error_sink is
  port (
    clk   : in  std_ulogic;
    fatal : in  std_ulogic;
    warn  : in  std_ulogic;
    seen  : out std_ulogic
  );
end entity error_sink;

architecture rtl of error_sink is
  signal warned : std_ulogic := '0';

  procedure note(signal flag : out std_ulogic) is
  begin
    fatal_seen <= '1';
  end procedure;
begin
  watch : process (clk) is
  begin
    if rising_edge(clk) then
      if fatal = '1' then
        note(fatal_seen);
      elsif warn = '1' then
        note(warned);
      end if;
    end if;
  end process watch;
  seen <= fatal_seen or warned;
end architecture rtl;
