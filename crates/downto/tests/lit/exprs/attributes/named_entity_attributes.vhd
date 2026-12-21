-- 'SIMPLE_NAME, 'PATH_NAME and 'INSTANCE_NAME are of type STRING for
-- any named entity (LRM 16.2.5); both reference tools accept every one.
-- RUN: downto exprs t.vhd | FileCheck %s
-- CHECK: work.e entity t.vhd
-- CHECK-NEXT: work.e(a) architecture t.vhd
-- CHECK-NEXT: 104..105 x : std.standard.integer
-- CHECK-NEXT: 185..198 e'simple_name : std.standard.string attribute simple_name
-- CHECK-NEXT: 228..239 s'path_name : std.standard.string attribute path_name
-- CHECK-NEXT: 269..286 lbl'instance_name : std.standard.string attribute instance_name
-- CHECK-NEXT: 316..329 f'simple_name : std.standard.string attribute simple_name
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
entity e is
end;
architecture a of e is
  function f (x : integer) return integer is
  begin
    return x;
  end;
  signal s : bit;
begin
  lbl : process is
    constant n1 : string := e'simple_name;
    constant n2 : string := s'path_name;
    constant n3 : string := lbl'instance_name;
    constant n4 : string := f'simple_name;
  begin
    wait;
  end process;
end;
