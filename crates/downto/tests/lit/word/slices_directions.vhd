-- A subprogram can have a slice for each direction of its actual, and choose by an
-- attribute of the index range. That is known at the call, so a condition that it
-- makes false has no slice in the items, whatever its other operands are (WS-5,
-- WS-9). The slices for u are ascending, those for d descending (LRM 8.5).
-- RUN: downto word --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: expr 4 : type 8 = (a = '1')
-- CHECK-NEXT: expr 5 : type 0 = d(n)
-- CHECK-NEXT: expr 11 : type 7 = (and d((n + 1) downto n))
-- CHECK-NEXT: expr 19 : type 8 = (a = '1')
-- CHECK-NEXT: expr 21 : type 8 = (expr 19 and true)
-- CHECK-NEXT: expr 25 : type 7 = (and u(n to (n + 1)))
-- CHECK-NEXT: expr 27 : type 0 = u(n)
-- CHECK-NEXT: expr 28 : type 0 = select expr 21: expr 25, else expr 27
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: items 0
-- CHECK-NEXT: item 0: assign x : type 5, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: data: (expr 5, (select (expr 4 and true): expr 11, else expr 5), expr 5, expr 5, expr 5, (select expr 4: expr 11, else expr 5))
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: items 1
-- CHECK-NEXT: item 1: assign y : type 5, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: data: (expr 28, expr 27, expr 28, (select ((a = '0') or false): expr 27, else expr 25), (select (expr 21 and (b = '1')): expr 25, else expr 27), (select expr 19: expr 25, else expr 27))
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: items 2
-- CHECK-NEXT: item 2: assign r : type 3, start run, from t.vhd:{{[0-9.]+}}, t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: data: select ((a = '1') and true): "0000" (3 downto 0) with ((n + 1) downto n) => d(1 downto 0), else "0000" (3 downto 0)
-- CHECK-NEXT: process in block 0 at t.vhd:{{[0-9.]+}}: items 3
-- CHECK-NEXT: item 3: assign z : type 3, start run, from t.vhd:{{[0-9.]+}}
-- CHECK-NEXT: data: r
-- CHECK-NEXT: sources of x: item 0; unresolved
-- CHECK-NEXT: sources of y: item 1; unresolved
-- CHECK-NEXT: sources of z: item 3; unresolved
-- CHECK-NEXT: sources of r: item 2; unresolved
-- FILE: t.vhd
entity top is
  port (a, b : in bit; n : in natural range 0 to 2; d : in bit_vector(3 downto 0); u : in bit_vector(0 to 3);
        x, y : out bit_vector(0 to 5); z : out bit_vector(3 downto 0));
end entity;
architecture rtl of top is
  function last(s : bit_vector; e : bit; k : natural) return bit is
  begin
    if e = '1' and s'ascending then
      return and s(k to k + 1);
    end if;
    return s(k);
  end function;
  function negated(s : bit_vector; e : bit; k : natural) return bit is
  begin
    if e = '1' and not s'ascending then
      return and s(k + 1 downto k);
    end if;
    return s(k);
  end function;
  function compared(s : bit_vector; e : bit; k : natural) return bit is
  begin
    if e = '1' and s'left < s'right then
      return and s(k to k + 1);
    end if;
    return s(k);
  end function;
  function either(s : bit_vector; e : bit; k : natural) return bit is
  begin
    if e = '0' or not s'ascending then
      return s(k);
    else
      return and s(k to k + 1);
    end if;
  end function;
  function kept(s : bit_vector; e, f : bit; k : natural) return bit is
    constant up : boolean := s'ascending;
  begin
    if (e = '1' and up) and f = '1' then
      return and s(k to k + 1);
    end if;
    return s(k);
  end function;
  function chosen(s : bit_vector; e : bit; k : natural) return bit is
  begin
    if e = '1' then
      case s'ascending is
        when true => return and s(k to k + 1);
        when false => return and s(k + 1 downto k);
      end case;
    end if;
    return s(k);
  end function;
  procedure put(signal s : inout bit_vector; e : in bit; k : in natural; v : in bit_vector(1 downto 0)) is
  begin
    if s'ascending and e = '1' then
      s(k to k + 1) <= v;
    end if;
    if e = '1' and not s'ascending then
      s(k + 1 downto k) <= v;
    end if;
  end procedure;
  signal r : bit_vector(3 downto 0);
begin
  x <= (last(d, a, n), negated(d, a, n), compared(d, a, n), either(d, a, n), kept(d, a, b, n), chosen(d, a, n));
  y <= (last(u, a, n), negated(u, a, n), compared(u, a, n), either(u, a, n), kept(u, a, b, n), chosen(u, a, n));
  process (all)
  begin
    r <= (others => '0');
    put(r, a, n, d(1 downto 0));
  end process;
  z <= r;
end architecture;
