-- RUN: not downto design --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: unit 0: work.top(rtl)
-- CHECK: type 0: integer = std.standard.integer range -2147483648 to 2147483647
-- CHECK-NEXT: type 1: std.standard.integer range -2147483648 to 2147483647
-- CHECK-NEXT: unknown 0: what else the process is sensitive to: unsupported, DT0600 at t.vhd:{{[0-9.]+}}: what else the process is sensitive to is read in a subprogram whose signals are not known here (in work.top(rtl))
-- CHECK-NEXT: port i : in type 0, unresolved at
-- CHECK-NEXT: port o : out type 0, unresolved at
-- CHECK-NEXT: global 0 work.pi.gs : type 0, unresolved = 1 at
-- CHECK-NEXT: global 1 work.pj.gs : type 0, unresolved = 1 at
-- CHECK-NEXT: process in block 0: process on i, unknown 0 at
-- CHECK-NEXT: o <= (subprogram 1(i) + subprogram 3(i)) : type 1
-- CHECK-NEXT: subprogram 0: impure function work.pi(body).outer[std.standard.integer return std.standard.integer].l1.lf[std.standard.integer return std.standard.integer] return type 0 in subprogram 1 at
-- CHECK-NEXT: parameter a : constant in type 0 at
-- CHECK-NEXT: return value (((a + 7) + global 0) + 3) : type 1
-- CHECK-NEXT: subprogram 1: impure function work.pi.outer[std.standard.integer return std.standard.integer] return type 0 at
-- CHECK-NEXT: parameter n : constant in type 0 at
-- CHECK-NEXT: constant y of work.pi(body).outer[std.standard.integer return std.standard.integer].l1 : type 0 = 7 at
-- CHECK-NEXT: return value subprogram 0(n) : type 0
-- CHECK-NEXT: subprogram 2: impure function work.pj(body).outer[std.standard.integer return std.standard.integer].l1.lf[std.standard.integer return std.standard.integer] return type 0 in subprogram 3 at
-- CHECK-NEXT: parameter a : constant in type 0 at
-- CHECK-NEXT: return value (((a + 7) + global 1) + 8) : type 1
-- CHECK-NEXT: subprogram 3: impure function work.pj.outer[std.standard.integer return std.standard.integer] return type 0 at
-- CHECK-NEXT: parameter n : constant in type 0 at
-- CHECK-NEXT: constant y of work.pj(body).outer[std.standard.integer return std.standard.integer].l1 : type 0 = 7 at
-- CHECK-NEXT: return value subprogram 2(n) : type 0
-- CHECK: error[DT0420]: function lf of package instance work.pi reads the signal gs,
-- CHECK: error[DT0420]: function lf of package instance work.pj reads the signal gs,

-- FILE: t.vhd
package gp is
  generic (w : natural := 8; type t);
  signal gs : integer := 1;
  type vec is array (0 to w) of t;
  package lp is
    generic (y : integer);
    impure function lf(a : integer) return integer;
  end package;
  impure function outer(n : integer) return integer;
end package;
package body gp is
  package body lp is
    impure function lf(a : integer) return integer is begin return a + y + gs + w; end;
  end package body;
  impure function outer(n : integer) return integer is
    package l1 is new lp generic map (y => 7);
  begin
    return l1.lf(n);
  end;
end package body;
package pi is new work.gp generic map (w => 3, t => bit);
package pj is new work.gp generic map (t => boolean);
entity top is port (i : in integer; o : out integer); end entity;
architecture rtl of top is
begin
  process (all) begin o <= work.pi.outer(i) + work.pj.outer(i); end process;
end architecture;
