package wires_pkg is
  type wire is ('Z', '0', '1', 'X');
  type wire_vector is array (natural range <>) of wire;

  function resolve_wire(drivers : wire_vector) return wire;
  subtype tri_wire is resolve_wire wire;
  subtype tri_bus is (resolve_wire) wire_vector;

  function wired_and(drivers : bit_vector) return bit;
  subtype od_bit is wired_and bit;

  subtype nibble is bit_vector(3 downto 0);
  type nibble_array is array (natural range <>) of nibble;
  function sticky_or(drivers : nibble_array) return nibble;
  subtype sticky_flags is sticky_or nibble;

  type claim_t is record
    busy  : boolean;
    owner : natural;
    count : natural;
  end record claim_t;
  type claim_array is array (natural range <>) of claim_t;
  function arbitrate(drivers : claim_array) return claim_t;
  subtype shared_claim is arbitrate claim_t;

  constant NO_CLAIM : claim_t := (busy => false, owner => 0, count => 0);

  function to_wire(b : bit) return wire;
  function pattern(id : natural; width : positive) return wire_vector;
  function idle_bus(width : positive) return wire_vector;
end package wires_pkg;

package body wires_pkg is
  type wire_table is array (wire, wire) of wire;
  constant TABLE : wire_table := (
    --  'Z'  '0'  '1'  'X'
    ('Z', '0', '1', 'X'),
    ('0', '0', 'X', 'X'),
    ('1', 'X', '1', 'X'),
    ('X', 'X', 'X', 'X'));

  function resolve_wire(drivers : wire_vector) return wire is
    variable result : wire := 'Z';
  begin
    for i in drivers'range loop
      result := TABLE(result, drivers(i));
    end loop;
    return result;
  end function;

  function wired_and(drivers : bit_vector) return bit is
  begin
    for i in drivers'range loop
      if drivers(i) = '0' then
        return '0';
      end if;
    end loop;
    return '1';
  end function;

  function sticky_or(drivers : nibble_array) return nibble is
    variable result : nibble := (others => '0');
  begin
    for i in drivers'range loop
      result := result or drivers(i);
    end loop;
    return result;
  end function;

  function arbitrate(drivers : claim_array) return claim_t is
    variable result : claim_t := NO_CLAIM;
  begin
    for i in drivers'range loop
      if drivers(i).busy then
        if not result.busy or drivers(i).owner < result.owner then
          result.owner := drivers(i).owner;
        end if;
        result.busy  := true;
        result.count := result.count + 1;
      end if;
    end loop;
    return result;
  end function;

  function to_wire(b : bit) return wire is
  begin
    if b = '1' then
      return '1';
    end if;
    return '0';
  end function;

  function pattern(id : natural; width : positive) return wire_vector is
    variable value  : natural := (id * 37 + 5) mod 2 ** width;
    variable result : wire_vector(width - 1 downto 0);
  begin
    for i in result'reverse_range loop
      result(i) := wire'val(1 + value mod 2);
      value     := value / 2;
    end loop;
    return result;
  end function;

  function idle_bus(width : positive) return wire_vector is
  begin
    return (1 to width => 'Z');
  end function;
end package body wires_pkg;
