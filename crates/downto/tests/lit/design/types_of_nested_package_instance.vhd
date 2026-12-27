-- RUN: downto design --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: unit 0: work.top(rtl)
-- CHECK: type 0: integer = std.standard.integer range -2147483648 to 2147483647
-- CHECK-NEXT: type 1: natural = std.standard.integer range 0 to 2147483647
-- CHECK-NEXT: type 2: rec = work.top(rtl).pa.rec record (a : type 0)
-- CHECK-NEXT: type 3: bit = std.standard.bit enumeration ('0', '1') range '0' to '1'
-- CHECK-NEXT: type 4: sw = std.standard.bit_vector array (type 1 range 3 downto 0) of type 3
-- CHECK-NEXT: type 5: std.standard.integer range 0 to 2
-- CHECK-NEXT: type 6: own = work.top(rtl).pa(body).y0.own array (type 5 range 0 to 2) of type 2
-- CHECK-NEXT: type 7: std.standard.integer range -2147483648 to 2147483647
-- CHECK-NEXT: type 8: std.standard.bit enumeration ('0', '1') range '0' to '1'
-- CHECK-NEXT: type 9: std.standard.boolean enumeration (false, true) range false to true
-- CHECK-NEXT: port i : in type 0, unresolved at
-- CHECK-NEXT: port o : out type 0, unresolved at
-- CHECK-NEXT: constant w of work.top(rtl).pa : type 1 = 3 at
-- CHECK-NEXT: signal gs of work.top(rtl).pa : type 2, unresolved at
-- CHECK-NEXT: constant d of work.top(rtl).pa(body).y0 : type 0 = 2 at
-- CHECK-NEXT: signal lr of work.top(rtl).pa(body).y0 : type 2, unresolved at
-- CHECK-NEXT: signal lw of work.top(rtl).pa(body).y0 : type 4, unresolved at
-- CHECK-NEXT: signal lo of work.top(rtl).pa(body).y0 : type 6, unresolved at
-- CHECK-NEXT: process in block 0: assignment on i at
-- CHECK-NEXT: o <= subprogram 1(i) : type 0
-- CHECK-NEXT: subprogram 0: impure function work.top(rtl).pa(body).y0.pp[work.top(rtl).gp.rec return work.top(rtl).gp.rec] return type 2 in block 0 at
-- CHECK-NEXT: parameter r : constant in type 2 at
-- CHECK-NEXT: variable q : type 6 at
-- CHECK-NEXT: variable z : type 4 at
-- CHECK-NEXT: q(0) := r
-- CHECK-NEXT: if (z(0) = '1') : type 9
-- CHECK-NEXT: return value lr
-- CHECK-NEXT: return value q(0)
-- CHECK-NEXT: subprogram 1: impure function work.top(rtl).pa.get[std.standard.integer return std.standard.integer] return type 0 in block 0 at
-- CHECK-NEXT: parameter a : constant in type 0 at
-- CHECK-NEXT: variable z : type 2 at
-- CHECK-NEXT: z := subprogram 0(gs) : type 2
-- CHECK-NEXT: return value ((z.a + lr.a) + 4) : type 7

-- FILE: t.vhd
entity top is port (i : in integer; o : out integer); end entity;
architecture rtl of top is
  package gp is
    generic (w : natural);
    type rec is record a : integer; end record;
    subtype sw is bit_vector(w downto 0);
    signal gs : rec;
    impure function get(a : integer) return integer;
    package l0 is
      generic (d : integer);
      signal lr : rec;
      signal lw : sw;
      type own is array (0 to d) of rec;
      signal lo : own;
      impure function pp(r : rec) return rec;
    end package;
  end package;
  package body gp is
    package body l0 is
      impure function pp(r : rec) return rec is variable q : own; variable z : sw; begin q(0) := r; if z(0) = '1' then return lr; end if; return q(0); end;
    end package body;
    package y0 is new l0 generic map (d => 2);
    impure function get(a : integer) return integer is variable z : rec; begin z := y0.pp(gs); return z.a + y0.lr.a + y0.lw'length; end;
  end package body;
  package pa is new gp generic map (w => 3);
begin
  o <= pa.get(i);
end architecture;
