package sort_generic_pkg is
  generic (
    type element_t;
    function "<"(a, b : element_t) return boolean is <>
  );
  subtype element is element_t;
  type element_vector is array (natural range <>) of element_t;

  function before(a, b : element_t) return boolean;
  function is_sorted(v : element_vector; ascending : boolean) return boolean;
  function sorted(v : element_vector) return element_vector;
end package sort_generic_pkg;

package body sort_generic_pkg is
  function before(a, b : element_t) return boolean is
  begin
    return a < b;
  end function;

  function is_sorted(v : element_vector; ascending : boolean) return boolean is
  begin
    for i in v'low to v'high - 1 loop
      if ascending and v(i + 1) < v(i) then
        return false;
      elsif not ascending and v(i) < v(i + 1) then
        return false;
      end if;
    end loop;
    return true;
  end function;

  function sorted(v : element_vector) return element_vector is
    variable r   : element_vector(0 to v'length - 1) := v;
    variable key : element_t;
    variable j   : integer;
  begin
    for i in 1 to r'high loop
      key := r(i);
      j   := i - 1;
      while j >= 0 and key < r(j) loop
        r(j + 1) := r(j);
        j := j - 1;
      end loop;
      r(j + 1) := key;
    end loop;
    return r;
  end function;
end package body sort_generic_pkg;

package packet_pkg is
  type packet is record
    priority : natural range 0 to 7;
    tag      : natural;
  end record packet;
  type packet_vector is array (natural range <>) of packet;

  function higher_priority(a, b : packet) return boolean;
  function less_int(a, b : integer) return boolean;
  function "<"(a, b : packet) return boolean;
end package packet_pkg;

package body packet_pkg is
  function higher_priority(a, b : packet) return boolean is
  begin
    return a.priority > b.priority;
  end function;

  function less_int(a, b : integer) return boolean is
  begin
    return a < b;
  end function;

  function "<"(a, b : packet) return boolean is
  begin
    return higher_priority(a, b);
  end function;
end package body packet_pkg;
