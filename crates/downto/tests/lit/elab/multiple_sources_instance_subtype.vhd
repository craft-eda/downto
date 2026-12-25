-- The resolution function a package gives to a subtype of its generic type is
-- that of the subtype in every instance of the package: two sources of such a
-- signal, of an element of an array of it and of an element of a record are
-- resolved. A signal of a subtype without one, beside them, is not (LRM
-- 4.9, 6.3, 6.4.2.3).
-- RUN: not downto elab --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: error[DT0458]: signal plain is not resolved and has 2 sources
-- CHECK-NOT: DT0458
-- FILE: t.vhd
package g is
  generic (
    type t;
    zero : t);
  type vector is array (natural range <>) of t;
  function pick (v : vector) return t;
  subtype r is pick t;
  subtype u is t;
  type list is array (natural range <>) of r;
  type pair is record
    first : r;
    second : r;
  end record;
end package;
package body g is
  function pick (v : vector) return t is
  begin
    for i in v'range loop
      return v(i);
    end loop;
    return zero;
  end function;
end package body;
package i is new work.g generic map (t => bit, zero => '0');
entity top is
end entity;
architecture rtl of top is
  signal scalar : work.i.r;
  signal elements : work.i.list(0 to 1);
  signal fields : work.i.pair;
  signal plain : work.i.u;
begin
  scalar <= '0';
  scalar <= '1';
  elements(1) <= '0';
  elements(1) <= '1';
  fields.second <= '0';
  fields.second <= '1';
  plain <= '0';
  plain <= '1';
end architecture;
