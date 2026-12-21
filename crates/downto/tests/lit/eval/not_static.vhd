-- Constants whose initial values read a generic or a signal are not locally
-- static (LRM 9.4.2); evaluation defers them with the reason and reports no
-- diagnostic. The bounds of a generic of an unconstrained type come from
-- the actual, so its attributes defer as `generic` too, also in a call. An
-- array type or subtype whose element subtype reads a generic prints its
-- index ranges.
-- A call of a subprogram of STD, whose body is not interpreted,
-- is deferred as a call. A call of a declared function and an aggregate are
-- evaluated (see calls.vhd and aggregates.vhd); a call whose actual reads
-- a generic defers as `generic`, unless the read is skipped by a short
-- circuit.
-- RUN: downto eval t.vhd | FileCheck %s
-- CHECK: work.e entity t.vhd
-- CHECK-NEXT: work.e(a) architecture t.vhd
-- CHECK-NEXT:   type work.e(a).cells = array (0 to 1)
-- CHECK-NEXT:   type work.e(a).open_cells = array (<>)
-- CHECK-NEXT:   type work.e(a).any_cells = array (<>)
-- CHECK-NEXT:   subtype work.e(a).sized_cells = array (0 to 3)
-- CHECK-NEXT:   constant work.e(a).from_generic : deferred (generic)
-- CHECK-NEXT:   constant work.e(a).generic_length : deferred (generic)
-- CHECK-NEXT:   constant work.e(a).generic_in_call : deferred (generic)
-- CHECK-NEXT:   constant work.e(a).from_signal : deferred (object)
-- CHECK-NEXT:   constant work.e(a).from_std_call : deferred (call)
-- CHECK-NEXT:   constant work.e(a).from_call = 1
-- CHECK-NEXT:   constant work.e(a).generic_actual : deferred (generic)
-- CHECK-NEXT:   constant work.e(a).short_actual = 0
-- CHECK-NEXT:   constant work.e(a).from_aggregate = "00" (1 downto 0)
-- CHECK-NEXT:   constant work.e(a).fine = 4
-- CHECK-NEXT:   constant work.e(a).uses_fine = 8
-- CHECK-NOT: {{[a-z]}}
-- FILE: t.vhd
entity e is
  generic (width : natural := 8; dial : string := "123");
end entity;
architecture a of e is
  signal s : natural := 3;
  type cell is record
    v : bit_vector;
  end record;
  type cells is array (0 to 1) of cell(v(width - 1 downto 0));
  type open_cells is array (natural range <>) of cell(v(width - 1 downto 0));
  type any_cells is array (natural range <>) of cell;
  subtype sized_cells is any_cells(0 to 3)(v(width - 1 downto 0));
  function f (x : integer) return integer is
  begin
    return x;
  end function;
  constant from_generic : natural := width - 1;
  constant generic_length : natural := dial'length;
  function dial_twice return natural is
    variable v : string(1 to 2 * dial'length);
  begin
    return v'length;
  end function;
  constant generic_in_call : natural := dial_twice;
  constant from_signal : natural := s;
  constant from_std_call : delay_length := now;
  constant from_call : integer := f(1);
  constant generic_actual : integer := f(width);
  function pick (b : boolean) return integer is
  begin
    if b then return 1; else return 0; end if;
  end function;
  constant short_actual : integer := pick(false and width > 3);
  constant from_aggregate : bit_vector(1 downto 0) := (others => '0');
  constant fine : natural := 4;
  constant uses_fine : natural := fine * 2;
begin
end architecture;
