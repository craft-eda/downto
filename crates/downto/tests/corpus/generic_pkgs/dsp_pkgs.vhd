package math_util is
  function clog2(n : positive) return natural;
  function is_pow2(n : positive) return boolean;
end package math_util;

package body math_util is
  function clog2(n : positive) return natural is
    variable bits  : natural := 0;
    variable value : natural := 1;
  begin
    while value < n loop
      value := value * 2;
      bits  := bits + 1;
    end loop;
    return bits;
  end function;

  function is_pow2(n : positive) return boolean is
  begin
    return 2 ** clog2(n) = n;
  end function;
end package body math_util;

package ring_buffer_pkg is
  generic (
    type element_t;
    DEPTH : positive;
    ZERO  : element_t
  );
  subtype index_t is natural range 0 to DEPTH - 1;
  type storage_t is array (index_t) of element_t;
  type ring_t is record
    data : storage_t;
    head : index_t;
    fill : natural range 0 to DEPTH;
  end record;
  function empty_ring return ring_t;
  function push(r : ring_t; e : element_t) return ring_t;
  function oldest(r : ring_t) return element_t;
  function is_full(r : ring_t) return boolean;
end package ring_buffer_pkg;

package body ring_buffer_pkg is
  function empty_ring return ring_t is
  begin
    return (data => (others => ZERO), head => 0, fill => 0);
  end function;

  function push(r : ring_t; e : element_t) return ring_t is
    variable n : ring_t := r;
  begin
    n.data(r.head) := e;
    n.head := (r.head + 1) mod DEPTH;
    if r.fill < DEPTH then
      n.fill := r.fill + 1;
    end if;
    return n;
  end function;

  function oldest(r : ring_t) return element_t is
  begin
    return r.data(r.head);
  end function;

  function is_full(r : ring_t) return boolean is
  begin
    return r.fill = DEPTH;
  end function;
end package body ring_buffer_pkg;

package accumulator_pkg is
  generic (
    type sample_t;
    type acc_t;
    function widen(s : sample_t) return acc_t;
    function "+"(l, r : acc_t) return acc_t is <>;
    function "-"(l, r : acc_t) return acc_t is <>
  );
  function update(acc : acc_t; incoming, outgoing : sample_t) return acc_t;
end package accumulator_pkg;

package body accumulator_pkg is
  function update(acc : acc_t; incoming, outgoing : sample_t) return acc_t is
  begin
    return acc + widen(incoming) - widen(outgoing);
  end function;
end package body accumulator_pkg;
