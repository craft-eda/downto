-- A choice in the default of a nested subprogram names a parameter of the
-- subprogram around it, which is of another list, so it is no error (LRM
-- 6.5.6.1). That the default is not static is a warning of its own.
-- RUN: downto types t.vhd 2>&1 | FileCheck %s
-- CHECK: t.vhd:152..162: warning[DT0902]: the default expression of an interface object is not static, as n is a parameter: it must be static (LRM 6.5.2, 9.4)
-- CHECK-NOT: error
-- FILE: t.vhd
package p is
end;
package body p is
  type t is array (integer range <>) of bit;
  procedure outer (n : in integer) is
    procedure inner (b : in t := (n => '1')) is
    begin
    end;
  begin
  end;
end;
