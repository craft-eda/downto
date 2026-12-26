library ieee;
use ieee.std_logic_1164.all;

package arbiter_pkg is
  type state_t is (idle, grant_a, grant_b, idle);
end package arbiter_pkg;

library ieee;
use ieee.std_logic_1164.all;
use work.arbiter_pkg.all;

entity arbiter is
  port (
    clk   : in  std_ulogic;
    req_a : in  std_ulogic;
    req_b : in  std_ulogic;
    gnt_a : out std_ulogic;
    gnt_b : out std_ulogic
  );
end entity arbiter;

architecture rtl of arbiter is
  signal state : state_t := grant_a;
begin
  process (clk) is
  begin
    if rising_edge(clk) then
      if req_a = '1' then
        state <= grant_a;
      elsif req_b = '1' then
        state <= grant_b;
      end if;
    end if;
  end process;
  gnt_a <= '1' when state = grant_a else '0';
  gnt_b <= '1' when state = grant_b else '0';
end architecture rtl;
