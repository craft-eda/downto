-- The JSON form of a register with an asynchronous branch and two clocks (WS-13).
-- RUN: downto word --format=json --top work.top t.vhd | FileCheck %s
-- CHECK: {"format":"downto-word","version":2,"design":{"format":"downto-design","version":6}
-- CHECK-SAME: {"type":0,"kind":"hold","span":[
-- CHECK-SAME: "kind":{"register":{"asynchronous":[{"condition":4,"value":7}],"clocks":[{"edge":{"clock":5,"direction":"rising","from":[2,6],"to":[3,7]},"data":9,"driven":false,"span":[2,275,289]},{"edge":{"clock":6,"direction":"falling","from":[1],"to":[0]},"data":11,"driven":true,"span":[2,313,320]}],"initial":{"value":0,"given":false}}},"start":{"wait":[5,6,2]},"delay":null,"settled":false,"spans":[
-- CHECK-SAME: [2,255,264],[2,295,302],[2,354,363]]}]
-- FILE: t.vhd
library ieee;
use ieee.std_logic_1164.all;
entity top is
  port (a, r, d : in std_logic; b : in bit; q : out std_logic);
end entity;
architecture rtl of top is
  signal g : bit;
begin
  g <= not b;
  process begin
    wait on a, g, r;
    if r = '1' then q <= '0';
    elsif rising_edge(a) then q <= d;
    elsif g'event and g = '0' then if d = '1' then q <= '1'; end if;
    end if;
  end process;
end architecture;
