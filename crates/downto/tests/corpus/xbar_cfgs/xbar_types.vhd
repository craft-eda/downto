library ieee;
use ieee.std_logic_1164.all;

package xbar_types is
  constant PAYLOAD_BITS : positive := 16;
  constant MAX_PORTS : positive := 16;

  subtype port_id is natural range 0 to MAX_PORTS - 1;

  type flit_t is record
    dest    : port_id;
    payload : std_ulogic_vector(PAYLOAD_BITS - 1 downto 0);
  end record;
  type flit_array is array (natural range <>) of flit_t;

  constant IDLE_FLIT : flit_t := (dest => 0, payload => 16x"DEAD");

  type arb_kind_t is (round_robin, fixed_priority);

  function onehot_index(v : std_ulogic_vector) return natural;
end package xbar_types;

package body xbar_types is
  function onehot_index(v : std_ulogic_vector) return natural is
    alias norm : std_ulogic_vector(v'length - 1 downto 0) is v;
  begin
    for i in norm'range loop
      if norm(i) = '1' then
        return i;
      end if;
    end loop;
    return 0;
  end function;
end package body xbar_types;

context xbar_context is
  library ieee;
  use ieee.std_logic_1164.all;
  use ieee.numeric_std.all;
  library xbar_ctx;
  use xbar_ctx.xbar_types.all;
end context xbar_context;
