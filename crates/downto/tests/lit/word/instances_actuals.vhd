-- The actual of a port of mode `in` that is no name of a signal, no conversion of
-- one and not static is the value of an anonymous signal with a driver of its own,
-- for the whole port or for the part of it (WS-11, LRM 6.5.6.3, 6.5.7.1, 14.3.5).
-- RUN: downto word --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: unit 1: work.top(rtl)
-- CHECK: port 0 => ieee.std_logic_1164."and"[ieee.std_logic_1164.std_ulogic, ieee.std_logic_1164.std_ulogic return ieee.std_logic_1164.std_ulogic](a, b) : type 6
-- CHECK-NEXT: port 1 => open
-- CHECK-NEXT: port 2 => q(0)
-- CHECK: port 0 => a
-- CHECK-NEXT: port 1 => w
-- CHECK-NEXT: port 2 => q(1)
-- CHECK: port 0 => '0'
-- CHECK-NEXT: port 1 => "0011" (3 downto 0)
-- CHECK-NEXT: port 2 => q(2)
-- CHECK: port 0 => subprogram 0(a) : type 0
-- CHECK-NEXT: port 1 => u as type 3
-- CHECK-NEXT: port 2 => q(3)
-- CHECK: port 0 => subprogram 0(ieee.std_logic_1164."and"[ieee.std_logic_1164.std_ulogic, ieee.std_logic_1164.std_ulogic return ieee.std_logic_1164.std_ulogic](a, b)) : type 0
-- CHECK-NEXT: port 1 => ieee.numeric_std."+"[ieee.numeric_std.unresolved_unsigned, std.standard.integer return ieee.numeric_std.unresolved_unsigned](u, 1) as type 10
-- CHECK-NEXT: port 2 => q(4)
-- CHECK: port 0 => a
-- CHECK-NEXT: port 1(3) => '1'
-- CHECK-NEXT: port 1(2) => ieee.std_logic_1164."not"[ieee.std_logic_1164.std_ulogic return ieee.std_logic_1164.std_ulogic](b) : type 6
-- CHECK-NEXT: port 1(1 downto 0) => ieee.std_logic_1164."and"[ieee.std_logic_1164.std_ulogic_vector, ieee.std_logic_1164.std_ulogic_vector return ieee.std_logic_1164.std_ulogic_vector](w(1 downto 0), w(3 downto 2)) : type 13
-- CHECK-NEXT: port 2 => q(5)
-- CHECK: port 0 => w(ieee.numeric_std.to_integer[ieee.numeric_std.unresolved_unsigned return std.standard.integer](w(1 downto 0) as type 14))
-- CHECK-NEXT: port 1 => open
-- CHECK-NEXT: port 2 => q(6)
-- CHECK: port 0 => a
-- CHECK-NEXT: port 1 => ieee.std_logic_1164."and"[ieee.std_logic_1164.std_ulogic_vector, ieee.std_logic_1164.std_ulogic_vector return ieee.std_logic_1164.std_ulogic_vector](w, w) : type 13
-- CHECK-NEXT: port 2 => q(7)
-- CHECK: port 0 => ieee.std_logic_1164."not"[ieee.std_logic_1164.std_ulogic return ieee.std_logic_1164.std_ulogic](a) : type 6
-- CHECK-NEXT: port 1 => open
-- CHECK-NEXT: port 2 => q(8)
-- CHECK: port 0 => ieee.std_logic_1164."not"[ieee.std_logic_1164.std_ulogic return ieee.std_logic_1164.std_ulogic](a) : type 6
-- CHECK-NEXT: port 1 => open
-- CHECK-NEXT: port 2 => q(9)
-- CHECK: data: w as type 5
-- CHECK-NEXT: signal <u0.i> in block 0 for instance 0 connection 0 at t.vhd:{{[0-9.]+}}: anonymous
-- CHECK-NEXT: assign <u0.i> : type 7, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: data: ieee.std_logic_1164."and"[ieee.std_logic_1164.std_ulogic, ieee.std_logic_1164.std_ulogic return ieee.std_logic_1164.std_ulogic](a, b)
-- CHECK-NEXT: signal <u1.i> in block 0 for instance 1 connection 0 at t.vhd:{{[0-9.]+}}: anonymous
-- CHECK-NEXT: assign <u1.i> : type 0, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: data: a
-- CHECK-NEXT: signal <u1.v> in block 0 for instance 1 connection 1 at t.vhd:{{[0-9.]+}}: anonymous
-- CHECK-NEXT: assign <u1.v> : type 3, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: data: w
-- CHECK-NEXT: signal <u4.i> in block 0 for instance 4 connection 0 at t.vhd:{{[0-9.]+}}: anonymous
-- CHECK-NEXT: assign <u4.i> : type 0, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: data: ieee.std_logic_1164."not"[ieee.std_logic_1164.std_ulogic return ieee.std_logic_1164.std_ulogic](ieee.std_logic_1164."and"[ieee.std_logic_1164.std_ulogic, ieee.std_logic_1164.std_ulogic return ieee.std_logic_1164.std_ulogic](a, b))
-- CHECK-NEXT: signal <u4.v> in block 0 for instance 4 connection 1 at t.vhd:{{[0-9.]+}}: anonymous
-- CHECK-NEXT: assign <u4.v> : type 3, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: data: ieee.numeric_std."+"[ieee.numeric_std.unresolved_unsigned, std.standard.integer return ieee.numeric_std.unresolved_unsigned](u, 1) as type 10 as type 3
-- CHECK-NEXT: signal <u5.v(2)> in block 0 for instance 5 connection 2 at t.vhd:{{[0-9.]+}}: anonymous
-- CHECK-NEXT: assign <u5.v(2)> : type 7, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: data: ieee.std_logic_1164."not"[ieee.std_logic_1164.std_ulogic return ieee.std_logic_1164.std_ulogic](b)
-- CHECK-NEXT: signal <u5.v(1 downto 0)> in block 0 for instance 5 connection 3 at t.vhd:{{[0-9.]+}}: anonymous
-- CHECK-NEXT: assign <u5.v(1 downto 0)> : type 11, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: data: ieee.std_logic_1164."and"[ieee.std_logic_1164.std_ulogic_vector, ieee.std_logic_1164.std_ulogic_vector return ieee.std_logic_1164.std_ulogic_vector](w(1 downto 0), w(3 downto 2)) as type 11
-- CHECK-NEXT: signal <u6.i> in block 0 for instance 6 connection 0 at t.vhd:{{[0-9.]+}}: anonymous
-- CHECK-NEXT: assign <u6.i> : type 2, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: data: w(ieee.numeric_std.to_integer[ieee.numeric_std.unresolved_unsigned return std.standard.integer](w(1 downto 0) as type 14))
-- CHECK-NEXT: signal <u7.v> in block 0 for instance 7 connection 1 at t.vhd:{{[0-9.]+}}: anonymous
-- CHECK-NEXT: assign <u7.v> : type 15, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: data: ieee.std_logic_1164."and"[ieee.std_logic_1164.std_ulogic_vector, ieee.std_logic_1164.std_ulogic_vector return ieee.std_logic_1164.std_ulogic_vector](w, w) as type 15
-- CHECK-NEXT: signal <u8.i> in block 0 for instance 8 connection 0 at t.vhd:{{[0-9.]+}}: anonymous
-- CHECK-NEXT: assign <u8.i> : type 7, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: data: ieee.std_logic_1164."not"[ieee.std_logic_1164.std_ulogic return ieee.std_logic_1164.std_ulogic](a)
-- CHECK-NEXT: sources of q: instance 0 connection 2, instance 1 connection 2, instance 2 connection 2, instance 3 connection 2, instance 4 connection 2, instance 5 connection 4, instance 6 connection 2, instance 7 connection 2, instance 8 connection 2, instance 9 connection 2; elements resolved
-- CHECK-NEXT: sources of u: item 0; elements resolved
-- FILE: t.vhd
library ieee;
use ieee.std_logic_1164.all;
entity leaf is
  port (
    i : in std_logic;
    v : in std_logic_vector(3 downto 0) := "0101";
    o : out std_logic);
end entity;
architecture rtl of leaf is
begin
  o <= i xor v(0);
end architecture;
library ieee;
use ieee.std_logic_1164.all;
use ieee.numeric_std.all;
entity top is
  port (
    a, b : in std_logic;
    w : in std_logic_vector(3 downto 0);
    q : out std_logic_vector(0 to 9));
end entity;
architecture rtl of top is
  component leaf is
    port (
      i : in std_logic;
      v : in std_logic_vector(0 to 3);
      o : out std_logic);
  end component;
  signal u : unsigned(3 downto 0);
  function flip(x : std_logic) return std_logic is
  begin
    return not x;
  end function;
  constant k : std_logic := '1';
begin
  u <= unsigned(w);
  -- An operator, and nothing for the default.
  u0 : entity work.leaf port map (i => a and b, o => q(0));
  -- A name with `inertial`, and one in parentheses.
  u1 : entity work.leaf port map (i => inertial a, v => (w), o => q(1));
  -- Values, one of them static with a signal nowhere.
  u2 : entity work.leaf port map (i => not k, v => "0011", o => q(2));
  -- A conversion function and a type conversion of a signal.
  u3 : entity work.leaf port map (i => flip(a), v => std_logic_vector(u), o => q(3));
  -- The same forms of an expression that names no signal.
  u4 : entity work.leaf
    port map (i => flip(a and b), v => std_logic_vector(u + 1), o => q(4));
  -- Parts of a port, each with its own actual.
  u5 : entity work.leaf
    port map (
      i => a, v(3) => '1', v(2) => not b, v(1 downto 0) => w(1 downto 0) and w(3 downto 2),
      o => q(5));
  -- A name that is not static.
  u6 : entity work.leaf
    port map (i => w(to_integer(unsigned(w(1 downto 0)))), o => q(6));
  -- The port of the component gives the index range.
  u7 : leaf port map (i => a, v => w and w, o => q(7));
  -- A predefined operator as an operator and by the form of a function call.
  u8 : entity work.leaf port map (i => not a, o => q(8));
  u9 : entity work.leaf port map (i => "not"(a), o => q(9));
end architecture;
