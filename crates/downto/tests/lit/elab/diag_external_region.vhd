-- A pathname names a path from the root of the design hierarchy, from the
-- innermost concurrent region around the external name or from a library
-- package (LRM 8.7). Each element before the object must name a region on
-- that path: the root design entity for the first element of an absolute
-- pathname, then labels of block, generate and component instantiation
-- statements, or a package. A circumflex above the root, a first element
-- that is not the root, a label that names nothing, an element that names an
-- object, and a package pathname naming a design unit that is not a package
-- are each reported once at the external name, and the names that bind are
-- not affected.
-- RUN: not downto elab --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: top: work.top(rtl)
-- CHECK-NEXT:   signal here : bit
-- CHECK-NEXT:   u: work.leaf(a)
-- CHECK-NEXT:     signal s : bit
-- CHECK-NEXT:   b: block
-- CHECK-NEXT:     external signal ^.^.here : bit -> ?
-- CHECK-NEXT:     external signal .other.u.s : bit -> ?
-- CHECK-NEXT:     external signal .top.v.s : bit -> ?
-- CHECK-NEXT:     external signal .top.here.s : bit -> ?
-- CHECK-NEXT:     external constant @work.leaf.k : integer -> ?
-- CHECK-NEXT:     external constant @nolib.p.k : integer -> ?
-- CHECK-NEXT:     external signal ^.here : bit -> :top:here
-- CHECK-NEXT:     external signal .top.u.s : bit -> :top:u:s
-- CHECK-NEXT:     external constant @work.p.k : integer -> @work.p.k
-- CHECK-NEXT: t.vhd:292..319: error[DT0459]: the pathname ^.^.here goes up past the root of the design hierarchy (LRM 8.7) (in instance :top)
-- CHECK-NEXT: t.vhd:343..372: error[DT0459]: the absolute pathname .other.u.s does not start with the root design entity top (LRM 8.7) (in instance :top)
-- CHECK-NEXT: t.vhd:396..423: error[DT0459]: v at :top is no block, generate statement or instance; the pathname .top.v.s names no region (LRM 8.7) (in instance :top)
-- CHECK-NEXT: t.vhd:453..483: error[DT0459]: here at :top is no block, generate statement or instance; the pathname .top.here.s names no region (LRM 8.7) (in instance :top)
-- CHECK-NEXT: t.vhd:533..534: error[DT0215]: entity work.leaf does not enclose this place
-- CHECK-NEXT: t.vhd:586..591: error[DT0206]: no library nolib is visible
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
package p is
  constant k : integer := 4;
end package;
entity leaf is
end entity;
architecture a of leaf is
  signal s : bit;
begin
end architecture;
entity top is
end entity;
architecture rtl of top is
  signal here : bit;
begin
  u : entity work.leaf;
  b : block
    alias up_past_root is << signal ^.^.here : bit >>;
    alias not_root is << signal .other.u.s : bit >>;
    alias no_label is << signal .top.v.s : bit >>;
    alias through_object is << signal .top.here.s : bit >>;
    alias not_package is << constant @work.leaf.k : integer >>;
    alias no_library is << constant @nolib.p.k : integer >>;
    alias ok_up is << signal ^.here : bit >>;
    alias ok_down is << signal .top.u.s : bit >>;
    alias ok_package is << constant @work.p.k : integer >>;
  begin
  end block;
end architecture;
