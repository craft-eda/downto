-- RUN: not downto design --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: unit 0: work.top(rtl)
-- CHECK: type 0: integer = std.standard.integer range -2147483648 to 2147483647
-- CHECK-NEXT: type 1: std.standard.integer range -2147483648 to 2147483647
-- CHECK-NEXT: type 2: natural = std.standard.integer range 0 to 2147483647
-- CHECK-NEXT: type 3: bit = std.standard.bit enumeration ('0', '1') range '0' to '1'
-- CHECK-NEXT: type 4: std.standard.bit_vector array (type 2 range 3 downto 0) of type 3
-- CHECK-NEXT: type 5: loc = work.pi(body).outer[std.standard.integer return std.standard.integer].loc record (a : type 4)
-- CHECK-NEXT: type 6: e = work.pi(body).outer[std.standard.integer return std.standard.integer].mid[std.standard.integer return std.standard.integer].l1.e enumeration (red, green) range red to green
-- CHECK-NEXT: type 7: work.pi(body).outer[std.standard.integer return std.standard.integer].mid[std.standard.integer return std.standard.integer].l1.e enumeration (red, green) range red to green
-- CHECK-NEXT: type 8: std.standard.boolean enumeration (false, true) range false to true
-- CHECK-NEXT: type 9: std.standard.bit_vector array (type 2 range 8 downto 0) of type 3
-- CHECK-NEXT: type 10: loc = work.pj(body).outer[std.standard.integer return std.standard.integer].loc record (a : type 9)
-- CHECK-NEXT: type 11: e = work.pj(body).outer[std.standard.integer return std.standard.integer].mid[std.standard.integer return std.standard.integer].l1.e enumeration (red, green) range red to green
-- CHECK-NEXT: type 12: work.pj(body).outer[std.standard.integer return std.standard.integer].mid[std.standard.integer return std.standard.integer].l1.e enumeration (red, green) range red to green
-- CHECK-NEXT: unknown 0: what else the process is sensitive to: unsupported, DT0600 at t.vhd:{{[0-9.]+}}: what else the process is sensitive to is read in a subprogram whose signals are not known here (in work.top(rtl))
-- CHECK-NEXT: unknown 1: a part of the value returned: unsupported, DT0600 at t.vhd:{{[0-9.]+}}: a part of the value returned is an alias of a package instance, which is not followed (in work.top(rtl))
-- CHECK-NEXT: unknown 2: the value returned: unsupported, DT0600 at t.vhd:{{[0-9.]+}}: the value returned is an alias of a package instance, which is not followed (in work.top(rtl))
-- CHECK-NEXT: unknown 3: a part of the value returned: unsupported, DT0600 at t.vhd:{{[0-9.]+}}: a part of the value returned is an alias of a package instance, which is not followed (in work.top(rtl))
-- CHECK-NEXT: unknown 4: the value returned: unsupported, DT0600 at t.vhd:{{[0-9.]+}}: the value returned is an alias of a package instance, which is not followed (in work.top(rtl))
-- CHECK-NEXT: port i : in type 0, unresolved at
-- CHECK-NEXT: port o : out type 0, unresolved at
-- CHECK-NEXT: global 0 work.pi.gs : type 0, unresolved = 1 at
-- CHECK-NEXT: global 1 work.pj.gs : type 0, unresolved = 1 at
-- CHECK-NEXT: process in block 0: process on i, unknown 0 at
-- CHECK-NEXT: o <= (subprogram 3(i) + subprogram 7(i)) : type 1
-- CHECK-NEXT: subprogram 0: impure function work.pi(body).outer[std.standard.integer return std.standard.integer].mid[std.standard.integer return std.standard.integer].l1.inner.df[std.standard.integer, work.pi(body).outer[std.standard.integer return std.standard.integer].mid[std.standard.integer return std.standard.integer].lp.u, work.pi(body).outer[std.standard.integer return std.standard.integer].mid[std.standard.integer return std.standard.integer].lp.e return std.standard.integer] return type 0 in subprogram 2 at
-- CHECK-NEXT: parameter a : constant in type 0 at
-- CHECK-NEXT: parameter x : constant in type 5 at
-- CHECK-NEXT: parameter c : constant in type 6 at
-- CHECK-NEXT: variable k : type 5 = x at
-- CHECK-NEXT: variable cc : type 6 = c at
-- CHECK-NEXT: if (cc = red) : type 8
-- CHECK-NEXT: return value unknown 2
-- CHECK-NEXT: return value ((((((a + 7) + 9) + global 0) + 3) + n) + m) : type 1
-- CHECK-NEXT: subprogram 1: impure function work.pi(body).outer[std.standard.integer return std.standard.integer].mid[std.standard.integer return std.standard.integer].l1.lf[std.standard.integer, work.pi(body).outer[std.standard.integer return std.standard.integer].mid[std.standard.integer return std.standard.integer].lp.u return std.standard.integer] return type 0 in subprogram 2 at
-- CHECK-NEXT: parameter a : constant in type 0 at
-- CHECK-NEXT: parameter x : constant in type 5 at
-- CHECK-NEXT: return value (subprogram 0(a, x, green) + unknown 1) : type 1
-- CHECK-NEXT: subprogram 2: impure function work.pi(body).outer[std.standard.integer return std.standard.integer].mid[std.standard.integer return std.standard.integer] return type 0 in subprogram 3 at
-- CHECK-NEXT: parameter m : constant in type 0 at
-- CHECK-NEXT: constant y of work.pi(body).outer[std.standard.integer return std.standard.integer].mid[std.standard.integer return std.standard.integer].l1 : type 0 = 7 at
-- CHECK-NEXT: constant z of work.pi(body).outer[std.standard.integer return std.standard.integer].mid[std.standard.integer return std.standard.integer].l1.inner : type 0 = 9 at
-- CHECK-NEXT: variable q : type 5 at
-- CHECK-NEXT: variable ee : type 6 at
-- CHECK-NEXT: return value (subprogram 1(m, q) + subprogram 0(m, q, ee)) : type 1
-- CHECK-NEXT: subprogram 3: impure function work.pi.outer[std.standard.integer return std.standard.integer] return type 0 at
-- CHECK-NEXT: parameter n : constant in type 0 at
-- CHECK-NEXT: return value subprogram 2(n) : type 0
-- CHECK-NEXT: subprogram 4: impure function work.pj(body).outer[std.standard.integer return std.standard.integer].mid[std.standard.integer return std.standard.integer].l1.inner.df[std.standard.integer, work.pj(body).outer[std.standard.integer return std.standard.integer].mid[std.standard.integer return std.standard.integer].lp.u, work.pj(body).outer[std.standard.integer return std.standard.integer].mid[std.standard.integer return std.standard.integer].lp.e return std.standard.integer] return type 0 in subprogram 6 at
-- CHECK-NEXT: parameter a : constant in type 0 at
-- CHECK-NEXT: parameter x : constant in type 10 at
-- CHECK-NEXT: parameter c : constant in type 11 at
-- CHECK-NEXT: variable k : type 10 = x at
-- CHECK-NEXT: variable cc : type 11 = c at
-- CHECK-NEXT: if (cc = red) : type 8
-- CHECK-NEXT: return value unknown 4
-- CHECK-NEXT: return value ((((((a + 7) + 9) + global 1) + 8) + n) + m) : type 1
-- CHECK-NEXT: subprogram 5: impure function work.pj(body).outer[std.standard.integer return std.standard.integer].mid[std.standard.integer return std.standard.integer].l1.lf[std.standard.integer, work.pj(body).outer[std.standard.integer return std.standard.integer].mid[std.standard.integer return std.standard.integer].lp.u return std.standard.integer] return type 0 in subprogram 6 at
-- CHECK-NEXT: parameter a : constant in type 0 at
-- CHECK-NEXT: parameter x : constant in type 10 at
-- CHECK-NEXT: return value (subprogram 4(a, x, green) + unknown 3) : type 1
-- CHECK-NEXT: subprogram 6: impure function work.pj(body).outer[std.standard.integer return std.standard.integer].mid[std.standard.integer return std.standard.integer] return type 0 in subprogram 7 at
-- CHECK-NEXT: parameter m : constant in type 0 at
-- CHECK-NEXT: constant y of work.pj(body).outer[std.standard.integer return std.standard.integer].mid[std.standard.integer return std.standard.integer].l1 : type 0 = 7 at
-- CHECK-NEXT: constant z of work.pj(body).outer[std.standard.integer return std.standard.integer].mid[std.standard.integer return std.standard.integer].l1.inner : type 0 = 9 at
-- CHECK-NEXT: variable q : type 10 at
-- CHECK-NEXT: variable ee : type 11 at
-- CHECK-NEXT: return value (subprogram 5(m, q) + subprogram 4(m, q, ee)) : type 1
-- CHECK-NEXT: subprogram 7: impure function work.pj.outer[std.standard.integer return std.standard.integer] return type 0 at
-- CHECK-NEXT: parameter n : constant in type 0 at
-- CHECK-NEXT: return value subprogram 6(n) : type 0
-- CHECK: t.vhd:{{[0-9.]+}}: warning[DT0600]: the value returned is an alias of a package instance, which is not followed (in work.top(rtl))
-- CHECK-NEXT: t.vhd:{{[0-9.]+}}: warning[DT0600]: a part of the value returned is an alias of a package instance, which is not followed (in work.top(rtl))
-- CHECK: error[DT0420]: function df of package instance work.pi reads the signal ias,
-- CHECK: error[DT0420]: function lf of package instance work.pi reads the signal ias,
-- CHECK: error[DT0420]: function df of package instance work.pj reads the signal ias,
-- CHECK: error[DT0420]: function lf of package instance work.pj reads the signal ias,

-- FILE: t.vhd
package gp is
  generic (w : natural := 8);
  signal gs : integer := 1;
  impure function outer(n : integer) return integer;
end package;
package body gp is
  impure function outer(n : integer) return integer is
    type loc is record a : bit_vector(w downto 0); end record;
    impure function mid(m : integer) return integer is
      package lp is
        generic (y : integer; type u);
        type e is (red, green);
        package deep is
          generic (z : integer);
          impure function df(a : integer; x : u; c : e) return integer;
        end package;
        package inner is new deep generic map (z => 9);
        alias ias is gs;
        impure function lf(a : integer; x : u) return integer;
      end package;
      package body lp is
        package body deep is
          impure function df(a : integer; x : u; c : e) return integer is variable k : u := x; variable cc : e := c; begin if cc = red then return ias; end if; return a + y + z + gs + w + n + m; end;
        end package body;
        impure function lf(a : integer; x : u) return integer is begin return inner.df(a, x, green) + ias; end;
      end package body;
      package l1 is new lp generic map (y => 7, u => loc);
      variable q : loc;
      variable ee : l1.e;
    begin
      return l1.lf(m, q) + l1.inner.df(m, q, ee);
    end;
  begin
    return mid(n);
  end;
end package body;
package pi is new work.gp generic map (w => 3);
package pj is new work.gp;
entity top is port (i : in integer; o : out integer); end entity;
architecture rtl of top is
begin
  process (all) begin o <= work.pi.outer(i) + work.pj.outer(i); end process;
end architecture;
