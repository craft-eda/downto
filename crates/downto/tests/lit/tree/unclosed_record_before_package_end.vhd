package p is
  type r is record a : integer;
  constant d : integer := 1;
end package;
-- RUN: not downto tree %s 2>&1 | FileCheck %s
-- CHECK: TypeDeclaration@15..44
-- CHECK: ConstantDeclaration@47..73
-- CHECK: End@74..77 end
-- CHECK-NEXT: Package@78..85 package
-- CHECK: input.vhd:44..44: error[DT0101]: expected 'end record'
-- CHECK-NOT: error[
