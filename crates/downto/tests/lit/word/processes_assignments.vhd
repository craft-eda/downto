-- The forms of an assignment in a process: conditional ones, those with an
-- aggregate as target, and `unaffected`, which assigns nothing (WS-5, LRM
-- 10.5.2.1, 10.5.3, 10.6.2.1, 10.6.3).
-- RUN: downto word --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: downto-word 1
-- CHECK-NEXT: downto-design 5
-- CHECK-NEXT: top: work.top(rtl)
-- CHECK: unit 0: work.top(rtl)
-- CHECK: expr 7 : type 5 = v as type 5
-- CHECK-NEXT: expr 11 : type 0 = expr 7(1)
-- CHECK-NEXT: expr 19 : type 5 = type 5'((expr 11 & (select (?? b): a, (?? c): expr 11, else expr 7(0))))
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: items 0
-- CHECK-NEXT: item 0: assign x : type 0, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: data: select (c = '1'): a, else b
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: items 1, 2
-- CHECK-NEXT: item 1: assign y : type 0, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: data: expr 19(0)
-- CHECK-NEXT: item 2: assign z : type 0, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: data: expr 19(1)
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: items 3, 4, 5
-- CHECK-NEXT: item 3: assign u : type 0, start run, from t.vhd:{{[0-9.]+}}, t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: data: select (?? c): b, else a
-- CHECK-NEXT: item 4: assign w : type 0, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: data: '1'
-- CHECK-NEXT: item 5: assign work.names.shared_net : type 0, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: data: a
-- CHECK-NEXT: sources of x: item 0; unresolved
-- CHECK-NEXT: sources of y: item 1; unresolved
-- CHECK-NEXT: sources of z: item 2; unresolved
-- CHECK-NEXT: sources of u: item 3; unresolved
-- CHECK-NEXT: sources of w: item 4; unresolved
-- CHECK-NEXT: sources of work.names.shared_net: item 5; unresolved
-- FILE: t.vhd
package names is
  signal shared_net : bit;
end package;
use work.names.all;
entity top is
  port (a, b, c : in bit; v : in bit_vector(1 downto 0); x, y, z, u, w : out bit);
end entity;
architecture rtl of top is
begin
  process (all) begin
    x <= a when c = '1' else b;
  end process;
  process (all)
    variable n, m : bit;
  begin
    (n, m) := v;
    n := a when b else m when c else n;
    (y, z) <= bit_vector'(m & n);
  end process;
  process (all) begin
    u <= a;
    u <= b when c else unaffected;
    u <= unaffected;
    w <= '1';
    shared_net <= a;
  end process;
end architecture;
