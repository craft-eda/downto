-- Methods with scalar, record, array and string parameters and results,
-- an access variable inside a protected body, a variable of another
-- protected type in it and a protected parameter without a default are
-- legal (LRM 5.6.2, 6.4.2.4, 6.5.2).
-- RUN: downto exprs t.vhd 2>&1 | FileCheck %s
-- CHECK: work.p package t.vhd
-- CHECK-NEXT: work.p package body t.vhd
-- CHECK-NEXT: 663..678 new integer'(0) : work.p.ip
-- CHECK-NEXT: 667..678 integer'(0) : std.standard.integer qualified
-- CHECK-NEXT: 675..678 (0) : std.standard.integer (from universal_integer)
-- CHECK-NEXT: 676..677 0 : std.standard.integer (from universal_integer)
-- CHECK-NEXT: 871..882 helper.tick : procedure via work.p.other.tick
-- CHECK-NEXT: 871..877 helper : work.p.other
-- CHECK-NEXT: 956..962 (0, 0) : work.p.pair
-- CHECK-NEXT: 957..958 0 : std.standard.integer (from universal_integer)
-- CHECK-NEXT: 960..961 0 : std.standard.integer (from universal_integer)
-- CHECK-NEXT: 1040..1049 cells.all : std.standard.integer dereference
-- CHECK-NEXT: 1040..1045 cells : work.p.ip
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
package p is
  type ip is access integer;
  type pair is record
    a, b : integer;
  end record;
  type other is protected
    procedure tick;
  end protected;
  type store is protected
    procedure put (x : in integer; y : inout pair; variable z : out bit_vector);
    procedure put (constant s : in string);
    impure function take return pair;
    impure function count return natural;
  end protected;
  procedure use_store (variable s : inout store);
end;
package body p is
  type other is protected body
    procedure tick is
    begin
    end;
  end protected body;
  type store is protected body
    variable helper : other;
    variable cells : ip := new integer'(0);
    procedure put (x : in integer; y : inout pair; variable z : out bit_vector) is
    begin
    end;
    procedure put (constant s : in string) is
      variable local : ip;
    begin
      helper.tick;
    end;
    impure function take return pair is
    begin
      return (0, 0);
    end;
    impure function count return natural is
    begin
      return cells.all;
    end;
  end protected body;
  procedure use_store (variable s : inout store) is
  begin
  end;
end;
