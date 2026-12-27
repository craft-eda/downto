-- RUN: downto design --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: unit 0: work.top(rtl)
-- CHECK: type 0: integer = std.standard.integer range -2147483648 to 2147483647
-- CHECK-NEXT: type 1: std.standard.integer range -2147483648 to 2147483647
-- CHECK-NEXT: port i : in type 0, unresolved at
-- CHECK-NEXT: port o : out type 0, unresolved at
-- CHECK-NEXT: constant w of work.top(rtl).pa : type 0 = 3 at
-- CHECK-NEXT: process in block 0: assignment on i at
-- CHECK-NEXT: o <= subprogram 2(i) : type 0
-- CHECK-NEXT: subprogram 0: function work.top(rtl).inc[std.standard.integer return std.standard.integer] return type 0 in block 0 at
-- CHECK-NEXT: parameter a : constant in type 0 at
-- CHECK-NEXT: return value (a + 1) : type 1
-- CHECK-NEXT: subprogram 1: function work.top(rtl).pa(body).outer[std.standard.integer return std.standard.integer].l1.lf[std.standard.integer return std.standard.integer] return type 0 in subprogram 2 at
-- CHECK-NEXT: parameter a : constant in type 0 at
-- CHECK-NEXT: return value (subprogram 0(a) + w) : type 1
-- CHECK-NEXT: subprogram 2: function work.top(rtl).pa.outer[std.standard.integer return std.standard.integer] return type 0 in block 0 at
-- CHECK-NEXT: parameter n : constant in type 0 at
-- CHECK-NEXT: return value subprogram 1(n) : type 0

-- FILE: t.vhd
entity top is port (i : in integer; o : out integer); end entity;
architecture rtl of top is
  package gp is
    generic (w : integer; function nx(a : integer) return integer);
    function outer(n : integer) return integer;
  end package;
  package body gp is
    function outer(n : integer) return integer is
      package lp is
        generic (function cb(a : integer) return integer);
        function lf(a : integer) return integer;
      end package;
      package body lp is
        function lf(a : integer) return integer is begin return cb(a) + w; end;
      end package body;
      package l1 is new lp generic map (cb => nx);
    begin
      return l1.lf(n);
    end;
  end package body;
  function inc(a : integer) return integer is begin return a + 1; end;
  package pa is new gp generic map (w => 3, nx => inc);
begin
  o <= pa.outer(i);
end architecture;
