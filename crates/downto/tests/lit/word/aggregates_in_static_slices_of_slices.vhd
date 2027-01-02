-- A slice with static bounds keeps them where it is one of a slice, or of an
-- element, whose place is not static: the aggregate that is assigned to it has its
-- index range, so `3 => a, 2 => b` gives a to the left element of `3 downto 2`. A
-- part of the other direction is an error there too. The choices of an aggregate
-- for a null slice, the last one here, are not checked (DS-9, WS-9, LRM 8.5,
-- 9.3.3.3).
-- RUN: downto word --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: downto-word 1
-- CHECK: type 9: std.standard.bit_vector array (type 0 range 3 downto 2) of type 1
-- CHECK-NEXT: type 10: std.standard.bit_vector array (type 0 range 2 downto 1) of type 1
-- CHECK-NEXT: type 11: std.standard.bit_vector array (type 0 range 1 downto 0) of type 1
-- CHECK-NEXT: type 12: work.top(rtl).words array (type 0 range <>) of type 4
-- CHECK-NEXT: type 13: work.top(rtl).words array (type 0 range 2 downto 1) of type 4
-- CHECK-NEXT: type 14: std.standard.integer range 0 to 2147483647
-- CHECK-NEXT: type 15: std.standard.bit_vector array (type 0 range 1 downto 2) of type 1
-- CHECK-NEXT: port d : in type 2, unresolved at t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: port a : in type 1, unresolved at t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: port b : in type 1, unresolved at t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: port n : in type 3, unresolved at t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: port m : in type 3, unresolved at t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: port x : out type 2, unresolved at t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: port y : out type 2, unresolved at t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: port z : out type 2, unresolved at t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: port o : out type 2, unresolved at t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: port p : out type 2, unresolved at t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: signal w : type 5, unresolved at t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: signal u : type 5, unresolved at t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: signal r : type 6, unresolved at t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: type 16: std.standard.bit_vector array (type 0 range 7 downto 4) of type 1
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: items 0
-- CHECK-NEXT: item 0: assign x : type 2, start run, from t.vhd:{{[0-9.]+}}, t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: data: d with ((n + 3) downto n)(3 downto 2) => (3 => a, 2 => b)
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: items 1
-- CHECK-NEXT: item 1: assign y : type 2, start run, from t.vhd:{{[0-9.]+}}, t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: data: d with ((n + 2) downto n)(2 downto 1) => (others => a)
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: items 2
-- CHECK-NEXT: item 2: assign w : type 5, start run, from t.vhd:{{[0-9.]+}}, t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: data: (others => d(3 downto 0)) with (m)((n + 1) downto n)(1 downto 0) => (1 => a, 0 => b)
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: items 3
-- CHECK-NEXT: item 3: assign u : type 5, start run, from t.vhd:{{[0-9.]+}}, t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: data: (others => d(3 downto 0)) with ((n + 2) downto n)(2 downto 1) => (others => (3 => a, others => b))
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: items 4
-- CHECK-NEXT: item 4: assign r.f : type 2, start run, from t.vhd:{{[0-9.]+}}, t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: data: d with ((n + 3) downto n)(3 downto 2) => (3 => a, 2 => b)
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: items 5, 6, 7
-- CHECK-NEXT: item 5: assign z(7 downto 4) : type 16, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: data: d(7 downto 4)
-- CHECK-NEXT: item 6: assign z(3 downto 2) : type 9, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: data: (3 => a, 2 => b)
-- CHECK-NEXT: item 7: assign z(1 downto 0) : type 11, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: data: d(1 downto 0)
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: refused (unknown) at t.vhd:{{[0-9.]+}}: a slice with the direction downto has an aggregate with a part of the other direction as its value, which is an error (LRM 9.3.3.3)
-- CHECK-NEXT: without item: o
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: items 8
-- CHECK-NEXT: item 8: assign p : type 2, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: data: d
-- CHECK-NEXT: sources of x: item 0; unresolved
-- CHECK-NEXT: sources of y: item 1; unresolved
-- CHECK-NEXT: sources of z: item 5, item 6, item 7; unresolved
-- CHECK-NEXT: sources of o: process 6; unresolved
-- CHECK-NEXT: sources of p: item 8; unresolved
-- CHECK-NEXT: sources of w: item 2; unresolved
-- CHECK-NEXT: sources of u: item 3; unresolved
-- CHECK-NEXT: sources of r: item 4; unresolved
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: warning[DT0700]: the driver of o has no item: a slice with the direction downto has an aggregate with a part of the other direction as its value, which is an error (LRM 9.3.3.3) (in work.top(rtl))
-- FILE: t.vhd
entity top is
  port (d : in bit_vector(7 downto 0); a, b : in bit; n, m : in natural range 0 to 2; x, y, z, o, p : out bit_vector(7 downto 0));
end entity;
architecture rtl of top is
  type words is array (natural range <>) of bit_vector(3 downto 0);
  type rec is record f : bit_vector(7 downto 0); end record;
  signal w, u : words(3 downto 0);
  signal r : rec;
  procedure set(signal s : out bit_vector; k : in natural; a, b : in bit) is
  begin
    s(k + 2 downto k)(3 downto 2) <= (3 => a, 2 => b);
  end procedure;
begin
  process (all)
  begin
    x <= d;
    x(n + 3 downto n)(3 downto 2) <= (3 => a, 2 => b);
  end process;
  process (all)
  begin
    y <= d;
    y(n + 2 downto n)(2 downto 1) <= (others => a);
  end process;
  process (all)
  begin
    w <= (others => d(3 downto 0));
    w(m)(n + 1 downto n)(1 downto 0) <= (1 => a, 0 => b);
  end process;
  process (all)
  begin
    u <= (others => d(3 downto 0));
    u(n + 2 downto n)(2 downto 1) <= (others => (3 => a, others => b));
  end process;
  process (all)
  begin
    r.f <= d;
    r.f(n + 3 downto n)(3 downto 2) <= (3 => a, 2 => b);
  end process;
  process (all)
  begin
    z <= d;
    set(z, 1, a, b);
  end process;
  process (all)
  begin
    o <= d;
    o(n + 3 downto n)(3 downto 2) <= (2 to 3 => d(1 downto 0));
  end process;
  process (all)
  begin
    p <= d;
    p(n + 3 downto n)(1 downto 2) <= (2 => a, others => b);
  end process;
end architecture;
