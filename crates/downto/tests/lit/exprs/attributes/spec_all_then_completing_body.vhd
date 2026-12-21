-- A subprogram body that completes a declaration of the package declares
-- nothing in the package body, so it may follow a specification for all
-- functions there (LRM 7.2, 4.3). NVC accepts this; GHDL 6.1.0 rejects it.
-- RUN: downto exprs t.vhd | FileCheck %s
-- CHECK: work.p package t.vhd
-- CHECK-NEXT: work.p package body t.vhd
-- CHECK-NEXT: 129..130 1 : std.standard.integer (from universal_integer)
-- CHECK-NEXT: 182..183 1 : std.standard.integer (from universal_integer)
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
package p is
  function g return integer;
end;
package body p is
  attribute pin : integer;
  attribute pin of all : function is 1;
  function g return integer is
  begin
    return 1;
  end function;
end;
