-- An entity instantiation must name an entity.
-- RUN: not downto units top.vhd 2>&1 | FileCheck %s
-- CHECK: error[DT0204]: work.p is a package, expected an entity
-- FILE: top.vhd
package p is
end;
entity top is
end;
architecture rtl of top is
begin
  u1 : entity work.p;
end;
