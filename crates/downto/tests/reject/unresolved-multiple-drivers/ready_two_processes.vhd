library ieee;
use ieee.std_logic_1164.all;

entity handshake is
  port (
    clk     : in  std_ulogic;
    req     : in  std_ulogic;
    abort   : in  std_ulogic;
    ready   : out std_ulogic
  );
end entity handshake;

architecture rtl of handshake is
  signal rdy : std_ulogic := '0';
begin
  grant : process (clk) is
  begin
    if rising_edge(clk) then
      if req = '1' then
        rdy <= '1';
      end if;
    end if;
  end process grant;

  cancel : process (clk) is
  begin
    if rising_edge(clk) then
      if abort = '1' then
        rdy <= '0';
      end if;
    end if;
  end process cancel;

  ready <= rdy;
end architecture rtl;
