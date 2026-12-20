-- Inside a generic package and its body, a generic type and a generic
-- subprogram are named like ordinary declarations (LRM 6.5.3, 6.5.4).
-- RUN: downto bind e.vhd | FileCheck %s
-- CHECK: work.gp package e.vhd
-- CHECK-NEXT: 51..52 t -> work.gp.t@generic-type
-- CHECK-NEXT: 61..68 integer -> std.standard.integer@type
-- CHECK-NEXT: 90..91 t -> work.gp.t@generic-type
-- CHECK-NEXT: 100..107 integer -> std.standard.integer@type
-- CHECK-NEXT: work.gp package body e.vhd
-- CHECK-NEXT: 160..161 t -> work.gp.t@generic-type
-- CHECK-NEXT: 170..177 integer -> std.standard.integer@type
-- CHECK-NEXT: 200..204 conv -> work.gp.conv@generic-subprogram
-- CHECK-NEXT: 205..206 v -> work.gp(body).get.v@parameter
-- FILE: e.vhd
package gp is
  generic (type t; function conv(x : t) return integer);
  function get(v : t) return integer;
end package;
package body gp is
  function get(v : t) return integer is
  begin
    return conv(v);
  end function;
end package body;
