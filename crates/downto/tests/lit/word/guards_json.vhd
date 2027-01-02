-- The JSON form of a driver that a guard turns off (WS-10, WS-13).
-- RUN: downto word --format=json --top work.top t.vhd | FileCheck %s
-- CHECK: {"format":"downto-word","version":2,"design":{"format":"downto-design","version":6}
-- CHECK-SAME: "items":[{"process":0,"target":{"of":{"object":2},"part":[]},"type":0,"kind":{"tristate":{"enable":2,"data":3,"off":"null"}},"start":"run","delay":null,"settled":false,"spans":[
-- CHECK-SAME: [2,189,204]]}]
-- FILE: t.vhd
library ieee;
use ieee.std_logic_1164.all;
entity top is
  port (en, d : in std_logic; b : out std_logic bus);
end entity;
architecture rtl of top is
begin
  g : block (en = '1') begin
    b <= guarded d;
  end block;
end architecture;
