-- A black box has the value of each generic constant and each port of its
-- component, and an expression as an actual has an anonymous signal of the subtype
-- of the port of the component (WS-11, LRM 7.3.3, 14.5.4).
-- RUN: downto word --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: unit 0: work.top(rtl)
-- CHECK: type 14: ieee.std_logic_1164.std_ulogic_vector array (type 1 range 2 downto 0) of type 2
-- CHECK: instance m0 in block 0: black box work.top(rtl).macro at t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: generic width : type 4 = 2
-- CHECK-NEXT: generic name : type 7 = "abc" (1 to 3)
-- CHECK-NEXT: generic period : type 8 = 2000000 fs
-- CHECK-NEXT: generic invert : type 9 = true
-- CHECK-NEXT: port i : in type 0 = '1'
-- CHECK-NEXT: port v : in type 10
-- CHECK-NEXT: port o : out type 0
-- CHECK-NEXT: port z : inout type 0
-- CHECK-NEXT: port 0 => open
-- CHECK-NEXT: port 1(1) => ieee.std_logic_1164."or"[ieee.std_logic_1164.std_ulogic, ieee.std_logic_1164.std_ulogic return ieee.std_logic_1164.std_ulogic](a, b) : type 11
-- CHECK-NEXT: port 1(0) => '0'
-- CHECK-NEXT: port 2 => q(0)
-- CHECK-NEXT: port 3 => z
-- CHECK-NEXT: instance m1 in block 0: black box work.top(rtl).macro at t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: generic width : type 4 = 3
-- CHECK-NEXT: generic name : type 13 = "x" (1 to 1)
-- CHECK-NEXT: generic period : type 8 = 1000000000 fs
-- CHECK-NEXT: generic invert : type 9 = false
-- CHECK-NEXT: port i : in type 0 = '1'
-- CHECK-NEXT: port v : in type 14
-- CHECK-NEXT: port o : out type 0
-- CHECK-NEXT: port z : inout type 0
-- CHECK-NEXT: port 0 => a
-- CHECK-NEXT: port 1 => (others => a) : type 14
-- CHECK-NEXT: port 2 => q(1)
-- CHECK-NEXT: port 3 => open
-- CHECK-NEXT: signal <m0.v(1)> in block 0 for instance 0 connection 1 at t.vhd:{{[0-9.]+}}: anonymous
-- CHECK-NEXT: assign <m0.v(1)> : type 12, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: data: ieee.std_logic_1164."or"[ieee.std_logic_1164.std_ulogic, ieee.std_logic_1164.std_ulogic return ieee.std_logic_1164.std_ulogic](a, b)
-- CHECK-NEXT: signal <m1.i> in block 0 for instance 1 connection 0 at t.vhd:{{[0-9.]+}}: anonymous
-- CHECK-NEXT: assign <m1.i> : type 0, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: data: a
-- CHECK-NEXT: signal <m1.v> in block 0 for instance 1 connection 1 at t.vhd:{{[0-9.]+}}: anonymous
-- CHECK-NEXT: assign <m1.v> : type 14, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: data: (others => a)
-- CHECK-NEXT: sources of q: instance 0 connection 3, instance 1 connection 2; elements resolved
-- CHECK-NEXT: sources of z: instance 0 connection 4; resolved
-- FILE: t.vhd
library ieee;
use ieee.std_logic_1164.all;
entity top is
  port (a, b : in std_logic; q : out std_logic_vector(3 downto 0));
end entity;
architecture rtl of top is
  component macro is
    generic (
      width : integer := 4;
      name : string := "abc";
      period : time := 2 ns;
      invert : boolean);
    port (
      i : in std_logic := '1';
      v : in std_logic_vector(width - 1 downto 0);
      o : out std_logic;
      z : inout std_logic);
  end component;
  signal z : std_logic;
begin
  m0 : macro
    generic map (invert => true, width => 2)
    port map (v(1) => a or b, v(0) => '0', o => q(0), z => z);
  m1 : macro
    generic map (3, "x", 1 us, false)
    port map (i => inertial a, v => (others => a), o => q(1));
end architecture;
