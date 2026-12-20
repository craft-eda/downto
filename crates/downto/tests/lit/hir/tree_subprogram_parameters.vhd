-- Parameters default to constant for mode in and variable otherwise; files and signals say so.
-- RUN: downto hir p.vhd | FileCheck %s
-- CHECK: work.p package p.vhd
-- CHECK-NEXT: 0 procedure p1
-- CHECK-NEXT: 0 parameters
-- CHECK-NEXT: 0 constant a in : (subtype integer) [mark integer]
-- CHECK-NEXT: 1 variable b out : (subtype integer) [mark integer]
-- CHECK-NEXT: 2 variable c inout : (subtype integer) [mark integer]
-- CHECK-NEXT: 1 procedure p2
-- CHECK-NEXT: 0 parameters
-- CHECK-NEXT: 0 signal s in : (subtype bit) [mark bit]
-- CHECK-NEXT: 1 variable v in : (subtype integer) [mark integer]
-- CHECK-NEXT: 2 file f : (subtype text) [mark text]
-- CHECK-NEXT: 2 procedure p3
-- CHECK-NEXT: 0 parameters
-- CHECK-NEXT: 0 constant k in : (subtype integer) := 3 [mark integer]
-- CHECK-NEXT: 3 pure function f1 return integer [mark integer]
-- CHECK-NEXT: 0 parameters
-- CHECK-NEXT: 0 constant x in : (subtype integer) [mark integer]
-- CHECK-NEXT: 4 impure function f2 return integer [mark integer]
-- CHECK-NEXT: 5 function f3 return integer [mark integer]
-- CHECK-NEXT: 0 parameters
-- CHECK-NEXT: 0 constant x in : (subtype integer) [mark integer]
-- CHECK-NOT: {{[a-z]}}
-- FILE: p.vhd
package p is
  procedure p1 (a : integer; b : out integer; c : inout integer);
  procedure p2 (signal s : in bit; variable v : in integer; file f : text);
  procedure p3 (constant k : integer := 3);
  pure function f1 (x : integer) return integer;
  impure function f2 return integer;
  function f3 parameter (x : integer) return integer;
end package;
