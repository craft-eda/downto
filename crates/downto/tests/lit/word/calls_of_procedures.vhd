-- A call of a procedure in a process (WS-9). Variables are copied in at the call
-- and out at its end, a scalar always, so the parameter `x` of `twice` keeps its
-- value when the variable itself is assigned (LRM 4.2.2.2). One of mode `out` begins
-- with the leftmost value, whatever its actual has (LRM 4.2.2.2, note 2). The
-- element that an actual names is chosen at the call (LRM 10.7). A signal parameter
-- is its actual, whose driver is that of the process (LRM 4.2.2.3, 14.7.2). A
-- procedure of the process assigns its signals and variables, and `return` ends one
-- (LRM 10.13). A procedure that drives nothing need not be called.
-- RUN: downto word --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: downto-word 1
-- CHECK-NEXT: downto-design 6
-- CHECK-NEXT: top: work.top(rtl)
-- CHECK: unit 0: work.top(rtl)
-- CHECK: expr 11 : type 2 = v with (i) => (not v(i))
-- CHECK-NEXT: expr 18 : type 7 = (a, i)
-- CHECK-NEXT: expr 41 : type 5 = (not a)
-- CHECK-NEXT: expr 44 : type 8 = (b = '1')
-- CHECK-NEXT: expr 68 : type 12 = v as type 12
-- CHECK-NEXT: process swapped in block 0 at t.vhd:{{[0-9.]+}}: items 0
-- CHECK-NEXT: item 0: assign z : type 2, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: data: (3 => v(0), 2 downto 1 => v(2 downto 1), 0 => v(3))
-- CHECK-NEXT: process chosen in block 0 at t.vhd:{{[0-9.]+}}: items 1, 2
-- CHECK-NEXT: item 1: assign y(0) : type 0, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: data: expr 11(3)
-- CHECK-NEXT: item 2: assign y(1) : type 0, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: data: expr 11(0)
-- CHECK-NEXT: process fields in block 0 at t.vhd:{{[0-9.]+}}: items 3, 4
-- CHECK-NEXT: item 3: assign y(2) : type 0, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: data: expr 18.f
-- CHECK-NEXT: item 4: assign y(3) : type 0, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: data: v(expr 18.k)
-- CHECK-NEXT: process leftmost in block 0 at t.vhd:{{[0-9.]+}}: items 5
-- CHECK-NEXT: item 5: assign y(4) : type 0, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: data: select (a = '1'): '1', else '0'
-- CHECK-NEXT: process copied in block 0 at t.vhd:{{[0-9.]+}}: items 6, 7
-- CHECK-NEXT: item 6: assign y(5) : type 0, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: data: a
-- CHECK-NEXT: item 7: assign y(6) : type 0, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: data: a
-- CHECK-NEXT: process stored in block 0 at t.vhd:{{[0-9.]+}}: items 8, 9
-- CHECK-NEXT: item 8: register y(7) : type 0, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: rising c from '0' to '1': a
-- CHECK-NEXT: initial: 0, default
-- CHECK-NEXT: item 9: register y(8) : type 0, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: rising c from '0' to '1': b
-- CHECK-NEXT: initial: 0, default
-- CHECK-NEXT: process parts in block 0 at t.vhd:{{[0-9.]+}}: items 10, 11, 12
-- CHECK-NEXT: item 10: assign w(3) : type 0, start run, from t.vhd:{{[0-9.]+}}, t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: data: select (a = '1'): v(3), else a
-- CHECK-NEXT: item 11: assign w(2 downto 1) : type 16, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: data: v(2 downto 1)
-- CHECK-NEXT: item 12: assign w(0) : type 0, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: data: a
-- CHECK-NEXT: process outer in block 0 at t.vhd:{{[0-9.]+}}: items 13, 14
-- CHECK-NEXT: item 13: assign y(9) : type 0, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: data: select expr 44: expr 41, else a
-- CHECK-NEXT: item 14: assign y(10) : type 0, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: data: select expr 44: (not expr 41), else expr 41
-- CHECK-NEXT: process initial in block 0 at t.vhd:{{[0-9.]+}}: items 15
-- CHECK-NEXT: item 15: assign y(12) : type 0, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: data: ((not a) and b)
-- CHECK-NEXT: process nested in block 0 at t.vhd:{{[0-9.]+}}: items 16, 17, 18
-- CHECK-NEXT: item 16: assign r(3) : type 0, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: data: a
-- CHECK-NEXT: item 17: assign r(2) : type 0, start run, from t.vhd:{{[0-9.]+}}, t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: data: select (a = '1'): '0', else a
-- CHECK-NEXT: item 18: assign r(1 downto 0) : type 17, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: data: "10" (1 downto 0)
-- CHECK-NEXT: process once in block 0 at t.vhd:{{[0-9.]+}}: items 19
-- CHECK-NEXT: item 19: assign y(13) : type 0, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: data: '1'
-- CHECK-NEXT: process sliced in block 0 at t.vhd:{{[0-9.]+}}: items 20, 21, 22, 23
-- CHECK-NEXT: item 20: latch s(3) : type 0, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: enable: select (b = '1'): false, else true
-- CHECK-NEXT: data: b
-- CHECK-NEXT: initial: 0, default
-- CHECK-NEXT: item 21: latch s(2 downto 2) : type 18, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: enable: false
-- CHECK-NEXT: data: hold
-- CHECK-NEXT: initial: (0) (2 downto 2), default
-- CHECK-NEXT: item 22: assign s(1) : type 0, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: data: b
-- CHECK-NEXT: item 23: assign s(0) : type 0, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: data: a
-- CHECK-NEXT: process turned in block 0 at t.vhd:{{[0-9.]+}}: items 24, 25
-- CHECK-NEXT: item 24: assign x(3) : type 0, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: data: expr 68(3)
-- CHECK-NEXT: item 25: assign x(2 downto 0) : type 19, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: data: expr 68(0 to 2) as type 13 as type 19
-- CHECK-NEXT: process concurrent in block 0 at t.vhd:{{[0-9.]+}}: items 26
-- CHECK-NEXT: item 26: register y(11) : type 0, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: rising c from '0' to '1': b
-- CHECK-NEXT: initial: 0, default
-- CHECK-NEXT: process latched in block 0 at t.vhd:{{[0-9.]+}}: items 27, 28, 29
-- CHECK-NEXT: item 27: latch u(3) : type 0, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: enable: select (a = '1'): false, else true
-- CHECK-NEXT: data: a
-- CHECK-NEXT: initial: 0, default
-- CHECK-NEXT: item 28: latch u(2 downto 1) : type 16, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: enable: false
-- CHECK-NEXT: data: hold
-- CHECK-NEXT: initial: (0, 0) (2 downto 1), default
-- CHECK-NEXT: item 29: assign u(0) : type 0, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: data: a
-- CHECK-NEXT: process beside in block 0 at t.vhd:{{[0-9.]+}}: items 30
-- CHECK-NEXT: item 30: assign y(14) : type 0, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: data: a
-- CHECK-NEXT: sources of y: item 1, item 2, item 3, item 4, item 5, item 6, item 7, item 8, item 9, item 13, item 14, item 15, item 19, item 26, item 30; unresolved
-- CHECK-NEXT: sources of z: item 0; unresolved
-- CHECK-NEXT: sources of w: item 10, item 11, item 12; unresolved
-- CHECK-NEXT: sources of u: item 27, item 28, item 29; unresolved
-- CHECK-NEXT: sources of x: item 24, item 25; unresolved
-- CHECK-NEXT: sources of s: item 20, item 21, item 22, item 23; unresolved
-- CHECK-NEXT: sources of r: item 16, item 17, item 18; unresolved
-- FILE: t.vhd
entity top is
  port (c, a, b : in bit; v : in bit_vector(3 downto 0); i : in integer range 0 to 3);
end entity;
architecture rtl of top is
  type rec is record f : bit; k : integer range 0 to 3; end record;
  signal y : bit_vector(0 to 14);
  signal z, w, u, x, s, r : bit_vector(3 downto 0);
  procedure swap(variable x, y : inout bit) is
    constant t : bit := x;
  begin
    x := y;
    y := t;
  end procedure;
  procedure split(x : in rec; variable f : out bit; variable k : out integer) is
  begin
    f := x.f;
    k := x.k;
  end procedure;
  procedure first(variable x : out bit; set : boolean) is
  begin
    if set then
      x := '1';
    end if;
  end procedure;
  procedure store(signal c : in bit; d : bit; signal q : out bit) is
  begin
    if c'event and c = '1' then
      q <= d;
    end if;
  end procedure;
  function inverse(x : bit) return bit is
    variable r : bit;
  begin
    r := not x;
    return r;
  end function;
  procedure begun(x, d : bit; signal q : out bit) is
    variable t : bit := inverse(x);
  begin
    t := t and d;
    q <= t;
  end procedure;
  -- The elements match from left to right, whatever the index ranges are.
  procedure turn(signal d : in bit_vector(0 to 3); signal q : out bit_vector(0 to 3)) is
  begin
    q(0) <= d(3);
    q(1 to 3) <= d(0 to 2);
  end procedure;
  procedure part(signal d : in bit; signal q : inout bit_vector) is
  begin
    q(q'low) <= d;
    if d = '1' then
      return;
    end if;
    q(q'high) <= d;
  end procedure;
  -- `part` sees the index range of `q`, and not that of the signal.
  procedure through(signal d : in bit; signal q : inout bit_vector(0 to 3)) is
  begin
    q(1 to 3) <= "010";
    part(d, q(0 to 1));
  end procedure;
begin
  swapped : process (all)
    variable n : bit_vector(3 downto 0);
  begin
    n := v;
    swap(n(3), n(0));
    z <= n;
  end process;
  chosen : process (all)
    variable k : integer range 0 to 3;
    variable n : bit_vector(3 downto 0);
    procedure move(variable x : inout bit) is
    begin
      k := 0;
      x := not x;
    end procedure;
  begin
    k := i;
    n := v;
    move(n(k));
    y(0) <= n(3);
    y(1) <= n(k);
  end process;
  fields : process (all)
    variable r, s : rec;
  begin
    r := (a, i);
    split(r, k => s.k, f => s.f);
    y(2) <= s.f;
    y(3) <= v(s.k);
  end process;
  leftmost : process (all)
    variable n : bit;
  begin
    n := '1';
    first(n, a = '1');
    y(4) <= n;
  end process;
  copied : process (all)
    variable n, m : bit;
    procedure twice(variable x : inout bit) is
    begin
      n := not n;
      m := x;
    end procedure;
  begin
    n := a;
    m := '0';
    twice(n);
    y(5) <= m;
    y(6) <= n;
  end process;
  stored : process (c) begin store(c, a, y(7)); store(q => y(8), d => b, c => c); end process;
  parts : process (all) begin w <= v; part(a, w); end process;
  outer : process (all)
    procedure drive(x : bit) is
      procedure inner is begin y(9) <= x; end procedure;
    begin
      inner;
      y(10) <= not x;
    end procedure;
  begin
    drive(a);
    if b = '1' then
      drive(not a);
    end if;
  end process;
  initial : begun(a, b, y(12));
  nested : process (all) begin through(a, r); end process;
  -- It waits for nothing, so it runs once (LRM 11.4).
  once : begun('0', '1', y(13));
  sliced : process (all) begin part(b, s(3 downto 1)); s(0) <= a; end process;
  turned : process (all) begin turn(v, x); end process;
  concurrent : store(c, b, y(11));
  latched : part(a, u);
  beside : process (all)
    procedure idle is
    begin
      null;
    end procedure;
    procedure drive;
    procedure drive is
    begin
      y(14) <= a;
    end procedure;
    procedure quiet is
    begin
      null;
    end procedure;
  begin
    drive;
  end process;
end architecture;
