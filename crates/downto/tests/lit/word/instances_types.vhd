-- The types that the processes of a unit need stand before those of its
-- anonymous signals, so these move no number: `q(1 downto 0)` has type 9 with
-- and without the actuals. A type that both need is one entry (WS-11, WS-13).
-- RUN: downto word --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: unit 2: work.top(a)
-- CHECK: type 9: ieee.std_logic_1164.std_ulogic_vector array (type 2 range 1 downto 0) of type 3
-- CHECK-NEXT: type 10: std.standard.integer range 7 downto 0
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: items 0, 1, 2
-- CHECK: item 2: assign q(1 downto 0) : type 9, start run, from t.vhd:{{[0-9.]+}}
-- CHECK: signal <u.i> in block 0 for instance 0 connection 0 at t.vhd:{{[0-9.]+}}: anonymous
-- CHECK-NEXT: assign <u.i> : type 10, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: data: n
-- CHECK-NEXT: signal <w.v> in block 0 for instance 1 connection 0 at t.vhd:{{[0-9.]+}}: anonymous
-- CHECK-NEXT: assign <w.v> : type 9, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: data: (d & d) as type 9
-- FILE: t.vhd
library ieee;
use ieee.std_logic_1164.all;
entity l is
  port (i : in integer range 7 downto 0);
end entity;
architecture a of l is
begin
end architecture;
library ieee;
use ieee.std_logic_1164.all;
entity m is
  port (v : in std_logic_vector(1 downto 0));
end entity;
architecture a of m is
begin
end architecture;
library ieee;
use ieee.std_logic_1164.all;
entity top is
  port (n : in integer range 0 to 7; d : in std_logic;
        q : out std_logic_vector(3 downto 0));
end entity;
architecture a of top is
begin
  q <= d & 'Z' & d & d;
  u : entity work.l port map (i => (n));
  w : entity work.m port map (v => d & d);
end architecture;
