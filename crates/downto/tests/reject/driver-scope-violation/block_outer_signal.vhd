library ieee;
use ieee.std_logic_1164.all;

entity arb2 is
  port (
    clk  : in  std_ulogic;
    req  : in  std_ulogic_vector(1 downto 0);
    gnt  : out std_ulogic_vector(1 downto 0)
  );
end entity arb2;

architecture rtl of arb2 is
  signal last : std_ulogic := '0';
begin
  arbiter : block is
    procedure grant(signal g : out std_ulogic; who : std_ulogic) is
    begin
      last <= who;
    end procedure;
  begin
    pick : process (clk) is
    begin
      if rising_edge(clk) then
        gnt <= "00";
        if req(0) = '1' and (last = '1' or req(1) = '0') then
          grant(gnt(0), '0');
        elsif req(1) = '1' then
          grant(gnt(1), '1');
        end if;
      end if;
    end process pick;
  end block arbiter;
end architecture rtl;
