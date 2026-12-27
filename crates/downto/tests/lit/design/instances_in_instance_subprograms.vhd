-- RUN: downto design --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: unit 0: work.top(rtl)
-- CHECK: type 0: integer = std.standard.integer range -2147483648 to 2147483647
-- CHECK-NEXT: type 1: natural = std.standard.integer range 0 to 2147483647
-- CHECK-NEXT: type 2: bit = std.standard.bit enumeration ('0', '1') range '0' to '1'
-- CHECK-NEXT: type 3: std.standard.bit_vector array (type 1 range 1 to 2) of type 2
-- CHECK-NEXT: type 4: std.standard.integer range -2147483648 to 2147483647
-- CHECK-NEXT: type 5: std.standard.bit enumeration ('0', '1') range '0' to '1'
-- CHECK-NEXT: type 6: std.standard.integer range 0 to 1
-- CHECK-NEXT: type 7: vec = work.top(rtl).g.pi.vec array (type 6 range 0 to 1) of type 2
-- CHECK-NEXT: type 8: pair = work.top(rtl).g.pi(body).outer[std.standard.integer return std.standard.integer].l1.pair record (a : type 7; b : type 7)
-- CHECK-NEXT: type 9: std.standard.integer range 0 to 5
-- CHECK-NEXT: type 10: vec = work.top(rtl).g.pj.vec array (type 9 range 0 to 5) of type 0
-- CHECK-NEXT: type 11: pair = work.top(rtl).g.pj(body).outer[std.standard.integer return std.standard.integer].l1.pair record (a : type 10; b : type 10)
-- CHECK-NEXT: type 12: std.standard.integer range 0 to 2
-- CHECK-NEXT: type 13: vec = work.top(rtl).g.pi.vec array (type 12 range 0 to 2) of type 2
-- CHECK-NEXT: type 14: pair = work.top(rtl).g.pi(body).outer[std.standard.integer return std.standard.integer].l1.pair record (a : type 13; b : type 13)
-- CHECK-NEXT: type 15: std.standard.integer range 0 to 6
-- CHECK-NEXT: type 16: vec = work.top(rtl).g.pj.vec array (type 15 range 0 to 6) of type 0
-- CHECK-NEXT: type 17: pair = work.top(rtl).g.pj(body).outer[std.standard.integer return std.standard.integer].l1.pair record (a : type 16; b : type 16)
-- CHECK-NEXT: unknown 0: the value of constant c: unsupported, DT0600 at t.vhd:{{[0-9.]+}}: the value of constant c is not evaluated (local-instance) (in work.top(rtl))
-- CHECK-NEXT: unknown 1: the value of constant c: unsupported, DT0600 at t.vhd:{{[0-9.]+}}: the value of constant c is not evaluated (local-instance) (in work.top(rtl))
-- CHECK-NEXT: unknown 2: the value of constant c: unsupported, DT0600 at t.vhd:{{[0-9.]+}}: the value of constant c is not evaluated (local-instance) (in work.top(rtl))
-- CHECK-NEXT: unknown 3: the value of constant c: unsupported, DT0600 at t.vhd:{{[0-9.]+}}: the value of constant c is not evaluated (local-instance) (in work.top(rtl))
-- CHECK-NEXT: unknown 4: the value of constant c: unsupported, DT0600 at t.vhd:{{[0-9.]+}}: the value of constant c is not evaluated (local-instance) (in work.top(rtl))
-- CHECK-NEXT: unknown 5: the value of constant c: unsupported, DT0600 at t.vhd:{{[0-9.]+}}: the value of constant c is not evaluated (local-instance) (in work.top(rtl))
-- CHECK-NEXT: unknown 6: the value of constant c: unsupported, DT0600 at t.vhd:{{[0-9.]+}}: the value of constant c is not evaluated (local-instance) (in work.top(rtl))
-- CHECK-NEXT: unknown 7: the value of constant c: unsupported, DT0600 at t.vhd:{{[0-9.]+}}: the value of constant c is not evaluated (local-instance) (in work.top(rtl))
-- CHECK-NEXT: port i : in type 0, unresolved at
-- CHECK-NEXT: port o : out type 3, unresolved at
-- CHECK-NEXT: block 1 g in 0: for generate, m : type 4 = 1 at
-- CHECK-NEXT: constant w of work.top(rtl).g.pi : type 1 = 1 at
-- CHECK-NEXT: signal gs of work.top(rtl).g.pi : type 0, unresolved = 1 at
-- CHECK-NEXT: constant w of work.top(rtl).g.pj : type 1 = 5 at
-- CHECK-NEXT: signal gs of work.top(rtl).g.pj : type 0, unresolved = 1 at
-- CHECK-NEXT: block 2 g in 0: for generate, m : type 4 = 2 at
-- CHECK-NEXT: constant w of work.top(rtl).g.pi : type 1 = 2 at
-- CHECK-NEXT: signal gs of work.top(rtl).g.pi : type 0, unresolved = 1 at
-- CHECK-NEXT: constant w of work.top(rtl).g.pj : type 1 = 6 at
-- CHECK-NEXT: signal gs of work.top(rtl).g.pj : type 0, unresolved = 1 at
-- CHECK-NEXT: process in block 1: process on i at
-- CHECK-NEXT: o(1) <= type 2'val(((subprogram 7(i) + subprogram 15(i)) mod 2)) : type 5
-- CHECK-NEXT: process in block 2: process on i at
-- CHECK-NEXT: o(2) <= type 2'val(((subprogram 23(i) + subprogram 31(i)) mod 2)) : type 5
-- CHECK-NEXT: subprogram 0: impure function work.top(rtl).g.pi(body).outer[std.standard.integer return std.standard.integer].b1.get[std.standard.integer return std.standard.integer] return type 0 in subprogram 7 at
-- CHECK-NEXT: parameter a : constant in type 0 at
-- CHECK-NEXT: return value (((a + 7) + gs) + w) : type 4
-- CHECK-NEXT: subprogram 1: function work.top(rtl).g.pi.len[work.top(rtl).g.gp.vec return std.standard.integer] return type 0 in block 1 at
-- CHECK-NEXT: parameter x : constant in type 7 at
-- CHECK-NEXT: return value 2
-- CHECK-NEXT: subprogram 2: impure function work.top(rtl).g.pi(body).outer[std.standard.integer return std.standard.integer].l1.apply[work.lib.u return std.standard.integer] return type 0 in subprogram 7 at
-- CHECK-NEXT: parameter z : constant in type 7 at
-- CHECK-NEXT: variable p : type 8 at
-- CHECK-NEXT: p.a := z
-- CHECK-NEXT: return value subprogram 1(p.a) : type 0
-- CHECK-NEXT: subprogram 3: impure function work.top(rtl).g.pi(body).outer[std.standard.integer return std.standard.integer].p1(body).lf[std.standard.integer return std.standard.integer].l2.deep[std.standard.integer return std.standard.integer] return type 0 in subprogram 4 at
-- CHECK-NEXT: parameter b : constant in type 0 at
-- CHECK-NEXT: return value (((((((b + q) + c) + y) + w) + gs) + n) + a) : type 4
-- CHECK-NEXT: subprogram 4: impure function work.top(rtl).g.pi(body).outer[std.standard.integer return std.standard.integer].p1.lf[std.standard.integer return std.standard.integer] return type 0 in subprogram 7 at
-- CHECK-NEXT: parameter a : constant in type 0 at
-- CHECK-NEXT: constant q of work.top(rtl).g.pi(body).outer[std.standard.integer return std.standard.integer].p1(body).lf[std.standard.integer return std.standard.integer].l2 : type 0 = 5 at
-- CHECK-NEXT: return value subprogram 3(a) : type 0
-- CHECK-NEXT: subprogram 5: impure function work.top(rtl).g.pi(body).outer[std.standard.integer return std.standard.integer].p2(body).lf[std.standard.integer return std.standard.integer].l2.deep[std.standard.integer return std.standard.integer] return type 0 in subprogram 6 at
-- CHECK-NEXT: parameter b : constant in type 0 at
-- CHECK-NEXT: return value (((((((b + q) + c) + y) + w) + gs) + n) + a) : type 4
-- CHECK-NEXT: subprogram 6: impure function work.top(rtl).g.pi(body).outer[std.standard.integer return std.standard.integer].p2.lf[std.standard.integer return std.standard.integer] return type 0 in subprogram 7 at
-- CHECK-NEXT: parameter a : constant in type 0 at
-- CHECK-NEXT: constant q of work.top(rtl).g.pi(body).outer[std.standard.integer return std.standard.integer].p2(body).lf[std.standard.integer return std.standard.integer].l2 : type 0 = 5 at
-- CHECK-NEXT: return value subprogram 5(a) : type 0
-- CHECK-NEXT: subprogram 7: impure function work.top(rtl).g.pi.outer[std.standard.integer return std.standard.integer] return type 0 in block 1 at
-- CHECK-NEXT: parameter n : constant in type 0 at
-- CHECK-NEXT: constant y of work.top(rtl).g.pi(body).outer[std.standard.integer return std.standard.integer].b1 : type 0 = 7 at
-- CHECK-NEXT: constant y of work.top(rtl).g.pi(body).outer[std.standard.integer return std.standard.integer].p1 : type 0 = 1 at
-- CHECK-NEXT: constant c of work.top(rtl).g.pi(body).outer[std.standard.integer return std.standard.integer].p1 : type 0 = unknown 0 at
-- CHECK-NEXT: constant y of work.top(rtl).g.pi(body).outer[std.standard.integer return std.standard.integer].p2 : type 0 = 2 at
-- CHECK-NEXT: constant c of work.top(rtl).g.pi(body).outer[std.standard.integer return std.standard.integer].p2 : type 0 = unknown 1 at
-- CHECK-NEXT: variable v : type 7 at
-- CHECK-NEXT: return value (((subprogram 0(n) + subprogram 2(v)) + subprogram 4(n)) + subprogram 6(n)) : type 4
-- CHECK-NEXT: subprogram 8: impure function work.top(rtl).g.pj(body).outer[std.standard.integer return std.standard.integer].b1.get[std.standard.integer return std.standard.integer] return type 0 in subprogram 15 at
-- CHECK-NEXT: parameter a : constant in type 0 at
-- CHECK-NEXT: return value (((a + 7) + gs) + w) : type 4
-- CHECK-NEXT: subprogram 9: function work.top(rtl).g.pj.len[work.top(rtl).g.gp.vec return std.standard.integer] return type 0 in block 1 at
-- CHECK-NEXT: parameter x : constant in type 10 at
-- CHECK-NEXT: return value 6
-- CHECK-NEXT: subprogram 10: impure function work.top(rtl).g.pj(body).outer[std.standard.integer return std.standard.integer].l1.apply[work.lib.u return std.standard.integer] return type 0 in subprogram 15 at
-- CHECK-NEXT: parameter z : constant in type 10 at
-- CHECK-NEXT: variable p : type 11 at
-- CHECK-NEXT: p.a := z
-- CHECK-NEXT: return value subprogram 9(p.a) : type 0
-- CHECK-NEXT: subprogram 11: impure function work.top(rtl).g.pj(body).outer[std.standard.integer return std.standard.integer].p1(body).lf[std.standard.integer return std.standard.integer].l2.deep[std.standard.integer return std.standard.integer] return type 0 in subprogram 12 at
-- CHECK-NEXT: parameter b : constant in type 0 at
-- CHECK-NEXT: return value (((((((b + q) + c) + y) + w) + gs) + n) + a) : type 4
-- CHECK-NEXT: subprogram 12: impure function work.top(rtl).g.pj(body).outer[std.standard.integer return std.standard.integer].p1.lf[std.standard.integer return std.standard.integer] return type 0 in subprogram 15 at
-- CHECK-NEXT: parameter a : constant in type 0 at
-- CHECK-NEXT: constant q of work.top(rtl).g.pj(body).outer[std.standard.integer return std.standard.integer].p1(body).lf[std.standard.integer return std.standard.integer].l2 : type 0 = 5 at
-- CHECK-NEXT: return value subprogram 11(a) : type 0
-- CHECK-NEXT: subprogram 13: impure function work.top(rtl).g.pj(body).outer[std.standard.integer return std.standard.integer].p2(body).lf[std.standard.integer return std.standard.integer].l2.deep[std.standard.integer return std.standard.integer] return type 0 in subprogram 14 at
-- CHECK-NEXT: parameter b : constant in type 0 at
-- CHECK-NEXT: return value (((((((b + q) + c) + y) + w) + gs) + n) + a) : type 4
-- CHECK-NEXT: subprogram 14: impure function work.top(rtl).g.pj(body).outer[std.standard.integer return std.standard.integer].p2.lf[std.standard.integer return std.standard.integer] return type 0 in subprogram 15 at
-- CHECK-NEXT: parameter a : constant in type 0 at
-- CHECK-NEXT: constant q of work.top(rtl).g.pj(body).outer[std.standard.integer return std.standard.integer].p2(body).lf[std.standard.integer return std.standard.integer].l2 : type 0 = 5 at
-- CHECK-NEXT: return value subprogram 13(a) : type 0
-- CHECK-NEXT: subprogram 15: impure function work.top(rtl).g.pj.outer[std.standard.integer return std.standard.integer] return type 0 in block 1 at
-- CHECK-NEXT: parameter n : constant in type 0 at
-- CHECK-NEXT: constant y of work.top(rtl).g.pj(body).outer[std.standard.integer return std.standard.integer].b1 : type 0 = 7 at
-- CHECK-NEXT: constant y of work.top(rtl).g.pj(body).outer[std.standard.integer return std.standard.integer].p1 : type 0 = 1 at
-- CHECK-NEXT: constant c of work.top(rtl).g.pj(body).outer[std.standard.integer return std.standard.integer].p1 : type 0 = unknown 2 at
-- CHECK-NEXT: constant y of work.top(rtl).g.pj(body).outer[std.standard.integer return std.standard.integer].p2 : type 0 = 2 at
-- CHECK-NEXT: constant c of work.top(rtl).g.pj(body).outer[std.standard.integer return std.standard.integer].p2 : type 0 = unknown 3 at
-- CHECK-NEXT: variable v : type 10 at
-- CHECK-NEXT: return value (((subprogram 8(n) + subprogram 10(v)) + subprogram 12(n)) + subprogram 14(n)) : type 4
-- CHECK-NEXT: subprogram 16: impure function work.top(rtl).g.pi(body).outer[std.standard.integer return std.standard.integer].b1.get[std.standard.integer return std.standard.integer] return type 0 in subprogram 23 at
-- CHECK-NEXT: parameter a : constant in type 0 at
-- CHECK-NEXT: return value (((a + 7) + gs) + w) : type 4
-- CHECK-NEXT: subprogram 17: function work.top(rtl).g.pi.len[work.top(rtl).g.gp.vec return std.standard.integer] return type 0 in block 2 at
-- CHECK-NEXT: parameter x : constant in type 13 at
-- CHECK-NEXT: return value 3
-- CHECK-NEXT: subprogram 18: impure function work.top(rtl).g.pi(body).outer[std.standard.integer return std.standard.integer].l1.apply[work.lib.u return std.standard.integer] return type 0 in subprogram 23 at
-- CHECK-NEXT: parameter z : constant in type 13 at
-- CHECK-NEXT: variable p : type 14 at
-- CHECK-NEXT: p.a := z
-- CHECK-NEXT: return value subprogram 17(p.a) : type 0
-- CHECK-NEXT: subprogram 19: impure function work.top(rtl).g.pi(body).outer[std.standard.integer return std.standard.integer].p1(body).lf[std.standard.integer return std.standard.integer].l2.deep[std.standard.integer return std.standard.integer] return type 0 in subprogram 20 at
-- CHECK-NEXT: parameter b : constant in type 0 at
-- CHECK-NEXT: return value (((((((b + q) + c) + y) + w) + gs) + n) + a) : type 4
-- CHECK-NEXT: subprogram 20: impure function work.top(rtl).g.pi(body).outer[std.standard.integer return std.standard.integer].p1.lf[std.standard.integer return std.standard.integer] return type 0 in subprogram 23 at
-- CHECK-NEXT: parameter a : constant in type 0 at
-- CHECK-NEXT: constant q of work.top(rtl).g.pi(body).outer[std.standard.integer return std.standard.integer].p1(body).lf[std.standard.integer return std.standard.integer].l2 : type 0 = 5 at
-- CHECK-NEXT: return value subprogram 19(a) : type 0
-- CHECK-NEXT: subprogram 21: impure function work.top(rtl).g.pi(body).outer[std.standard.integer return std.standard.integer].p2(body).lf[std.standard.integer return std.standard.integer].l2.deep[std.standard.integer return std.standard.integer] return type 0 in subprogram 22 at
-- CHECK-NEXT: parameter b : constant in type 0 at
-- CHECK-NEXT: return value (((((((b + q) + c) + y) + w) + gs) + n) + a) : type 4
-- CHECK-NEXT: subprogram 22: impure function work.top(rtl).g.pi(body).outer[std.standard.integer return std.standard.integer].p2.lf[std.standard.integer return std.standard.integer] return type 0 in subprogram 23 at
-- CHECK-NEXT: parameter a : constant in type 0 at
-- CHECK-NEXT: constant q of work.top(rtl).g.pi(body).outer[std.standard.integer return std.standard.integer].p2(body).lf[std.standard.integer return std.standard.integer].l2 : type 0 = 5 at
-- CHECK-NEXT: return value subprogram 21(a) : type 0
-- CHECK-NEXT: subprogram 23: impure function work.top(rtl).g.pi.outer[std.standard.integer return std.standard.integer] return type 0 in block 2 at
-- CHECK-NEXT: parameter n : constant in type 0 at
-- CHECK-NEXT: constant y of work.top(rtl).g.pi(body).outer[std.standard.integer return std.standard.integer].b1 : type 0 = 7 at
-- CHECK-NEXT: constant y of work.top(rtl).g.pi(body).outer[std.standard.integer return std.standard.integer].p1 : type 0 = 1 at
-- CHECK-NEXT: constant c of work.top(rtl).g.pi(body).outer[std.standard.integer return std.standard.integer].p1 : type 0 = unknown 4 at
-- CHECK-NEXT: constant y of work.top(rtl).g.pi(body).outer[std.standard.integer return std.standard.integer].p2 : type 0 = 2 at
-- CHECK-NEXT: constant c of work.top(rtl).g.pi(body).outer[std.standard.integer return std.standard.integer].p2 : type 0 = unknown 5 at
-- CHECK-NEXT: variable v : type 13 at
-- CHECK-NEXT: return value (((subprogram 16(n) + subprogram 18(v)) + subprogram 20(n)) + subprogram 22(n)) : type 4
-- CHECK-NEXT: subprogram 24: impure function work.top(rtl).g.pj(body).outer[std.standard.integer return std.standard.integer].b1.get[std.standard.integer return std.standard.integer] return type 0 in subprogram 31 at
-- CHECK-NEXT: parameter a : constant in type 0 at
-- CHECK-NEXT: return value (((a + 7) + gs) + w) : type 4
-- CHECK-NEXT: subprogram 25: function work.top(rtl).g.pj.len[work.top(rtl).g.gp.vec return std.standard.integer] return type 0 in block 2 at
-- CHECK-NEXT: parameter x : constant in type 16 at
-- CHECK-NEXT: return value 7
-- CHECK-NEXT: subprogram 26: impure function work.top(rtl).g.pj(body).outer[std.standard.integer return std.standard.integer].l1.apply[work.lib.u return std.standard.integer] return type 0 in subprogram 31 at
-- CHECK-NEXT: parameter z : constant in type 16 at
-- CHECK-NEXT: variable p : type 17 at
-- CHECK-NEXT: p.a := z
-- CHECK-NEXT: return value subprogram 25(p.a) : type 0
-- CHECK-NEXT: subprogram 27: impure function work.top(rtl).g.pj(body).outer[std.standard.integer return std.standard.integer].p1(body).lf[std.standard.integer return std.standard.integer].l2.deep[std.standard.integer return std.standard.integer] return type 0 in subprogram 28 at
-- CHECK-NEXT: parameter b : constant in type 0 at
-- CHECK-NEXT: return value (((((((b + q) + c) + y) + w) + gs) + n) + a) : type 4
-- CHECK-NEXT: subprogram 28: impure function work.top(rtl).g.pj(body).outer[std.standard.integer return std.standard.integer].p1.lf[std.standard.integer return std.standard.integer] return type 0 in subprogram 31 at
-- CHECK-NEXT: parameter a : constant in type 0 at
-- CHECK-NEXT: constant q of work.top(rtl).g.pj(body).outer[std.standard.integer return std.standard.integer].p1(body).lf[std.standard.integer return std.standard.integer].l2 : type 0 = 5 at
-- CHECK-NEXT: return value subprogram 27(a) : type 0
-- CHECK-NEXT: subprogram 29: impure function work.top(rtl).g.pj(body).outer[std.standard.integer return std.standard.integer].p2(body).lf[std.standard.integer return std.standard.integer].l2.deep[std.standard.integer return std.standard.integer] return type 0 in subprogram 30 at
-- CHECK-NEXT: parameter b : constant in type 0 at
-- CHECK-NEXT: return value (((((((b + q) + c) + y) + w) + gs) + n) + a) : type 4
-- CHECK-NEXT: subprogram 30: impure function work.top(rtl).g.pj(body).outer[std.standard.integer return std.standard.integer].p2.lf[std.standard.integer return std.standard.integer] return type 0 in subprogram 31 at
-- CHECK-NEXT: parameter a : constant in type 0 at
-- CHECK-NEXT: constant q of work.top(rtl).g.pj(body).outer[std.standard.integer return std.standard.integer].p2(body).lf[std.standard.integer return std.standard.integer].l2 : type 0 = 5 at
-- CHECK-NEXT: return value subprogram 29(a) : type 0
-- CHECK-NEXT: subprogram 31: impure function work.top(rtl).g.pj.outer[std.standard.integer return std.standard.integer] return type 0 in block 2 at
-- CHECK-NEXT: parameter n : constant in type 0 at
-- CHECK-NEXT: constant y of work.top(rtl).g.pj(body).outer[std.standard.integer return std.standard.integer].b1 : type 0 = 7 at
-- CHECK-NEXT: constant y of work.top(rtl).g.pj(body).outer[std.standard.integer return std.standard.integer].p1 : type 0 = 1 at
-- CHECK-NEXT: constant c of work.top(rtl).g.pj(body).outer[std.standard.integer return std.standard.integer].p1 : type 0 = unknown 6 at
-- CHECK-NEXT: constant y of work.top(rtl).g.pj(body).outer[std.standard.integer return std.standard.integer].p2 : type 0 = 2 at
-- CHECK-NEXT: constant c of work.top(rtl).g.pj(body).outer[std.standard.integer return std.standard.integer].p2 : type 0 = unknown 7 at
-- CHECK-NEXT: variable v : type 16 at
-- CHECK-NEXT: return value (((subprogram 24(n) + subprogram 26(v)) + subprogram 28(n)) + subprogram 30(n)) : type 4
-- CHECK: t.vhd:{{[0-9.]+}}: warning[DT0600]: the value of constant c is not evaluated (local-instance) (in work.top(rtl))

-- FILE: t.vhd
package lib is
  generic (type u; function f(x : u) return integer);
  type pair is record a, b : u; end record;
  impure function apply(z : u) return integer;
end package;
package body lib is
  impure function apply(z : u) return integer is
    variable p : pair;
  begin
    p.a := z;
    return f(p.a);
  end function;
end package body;
entity top is
  port (i : in integer; o : out bit_vector(1 to 2));
end entity;
architecture rtl of top is
begin
  g : for m in 1 to 2 generate
    package gp is
      generic (w : natural := 8; type t);
      type vec is array (0 to w) of t;
      signal gs : integer := 1;
      package beside is
        generic (y : integer);
        impure function get(a : integer) return integer;
      end package;
      function len(x : vec) return integer;
      impure function outer(n : integer) return integer;
    end package;
    package body gp is
      package body beside is
        impure function get(a : integer) return integer is
        begin
          return a + y + gs + w;
        end function;
      end package body;
      function len(x : vec) return integer is
      begin
        return x'length;
      end function;
      impure function outer(n : integer) return integer is
        package b1 is new beside generic map (y => 7);
        package l1 is new work.lib generic map (u => vec, f => len);
        package lp is
          generic (y : integer);
          constant c : integer := y + w;
          impure function lf(a : integer) return integer;
        end package;
        package body lp is
          impure function lf(a : integer) return integer is
            package lp2 is
              generic (q : integer);
              impure function deep(b : integer) return integer;
            end package;
            package body lp2 is
              impure function deep(b : integer) return integer is
              begin
                return b + q + c + y + w + gs + n + a;
              end function;
            end package body;
            package l2 is new lp2 generic map (q => 5);
          begin
            return l2.deep(a);
          end function;
        end package body;
        package p1 is new lp generic map (y => 1);
        package p2 is new lp generic map (y => 2);
        variable v : vec;
      begin
        return b1.get(n) + l1.apply(v) + p1.lf(n) + p2.lf(n);
      end function;
    end package body;
    package pi is new gp generic map (w => m, t => bit);
    package pj is new gp generic map (w => m + 4, t => integer);
  begin
    process (all)
    begin
      o(m) <= bit'val((pi.outer(i) + pj.outer(i)) mod 2);
    end process;
  end generate;
end architecture;
