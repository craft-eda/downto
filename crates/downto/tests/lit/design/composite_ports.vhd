-- Record and array subtypes list the entries they are made of, which come
-- before them, and a record or nested array value has its elements in order
-- (DS-3, LRM 5.3.2, 5.3.3). A record with a resolved element says which.
-- RUN: downto design --top work.top t.vhd 2>&1 | FileCheck %s
-- CHECK: unit 0: work.top(rtl)
-- CHECK:   type [[BYTE:[0-9]+]]: byte_t = std.standard.bit_vector array (type {{[0-9]+}} range 7 downto 0) of type
-- CHECK:   type [[HEAD:[0-9]+]]: header_t = work.kinds.header_t record (valid : type {{[0-9]+}}; length : type {{[0-9]+}}; tag : type [[BYTE]])
-- CHECK:   type {{[0-9]+}}: table_t = work.kinds.table_t array (type {{[0-9]+}} range 0 to 1) of type [[BYTE]]
-- CHECK:   type {{[0-9]+}}: grid_t = work.kinds.grid_t array (type {{[0-9]+}} range 0 to 1, type {{[0-9]+}} range 2 downto 1) of type
-- CHECK:   generic header : type [[HEAD]] = (valid => '1', length => 3, tag => "10100101" (7 downto 0)) at
-- CHECK-NEXT:   generic rows : type {{[0-9]+}} = ("00000001" (7 downto 0), "11111111" (7 downto 0)) (0 to 1) at
-- CHECK-NEXT:   generic grid : type {{[0-9]+}} = (1, 2, 3, 4) (0 to 1) (2 downto 1) at
-- CHECK-NEXT:   port head : in type [[HEAD]], unresolved at
-- CHECK-NEXT:   port link : inout type {{[0-9]+}}, fields (resolved by ieee.std_logic_1164.resolved[ieee.std_logic_1164.std_ulogic_vector return ieee.std_logic_1164.std_ulogic]; unresolved) at
-- FILE: t.vhd
library ieee;
use ieee.std_logic_1164.all;
package kinds is
  subtype byte_t is bit_vector(7 downto 0);
  type header_t is record
    valid  : bit;
    length : natural range 0 to 15;
    tag    : byte_t;
  end record;
  type table_t is array (0 to 1) of byte_t;
  type grid_t is array (0 to 1, 2 downto 1) of integer;
  type link_t is record
    wire  : std_logic;
    level : integer;
  end record;
end package;
use work.kinds.all;
entity top is
  generic (
    header : header_t := ('1', 3, x"A5");
    rows   : table_t := (x"01", x"FF");
    grid   : grid_t := ((1, 2), (3, 4)));
  port (
    head : in header_t;
    link : inout link_t);
end entity;
architecture rtl of top is
begin
end architecture;
