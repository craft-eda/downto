-- Value-semantics ring buffer, usable in processes and functions alike.
package generic_fifo_pkg is
  generic (
    type element_t;
    DEPTH : positive;
    FILL  : element_t
  );

  subtype index_t is natural range 0 to DEPTH - 1;
  type storage_t is array (index_t) of element_t;

  type fifo_t is record
    data  : storage_t;
    head  : index_t;
    tail  : index_t;
    count : natural range 0 to DEPTH;
  end record;

  constant EMPTY_FIFO : fifo_t;

  function is_full(f : fifo_t) return boolean;
  function is_empty(f : fifo_t) return boolean;
  function push(f : fifo_t; item : element_t) return fifo_t;
  function pop(f : fifo_t) return fifo_t;
  function peek(f : fifo_t) return element_t;
end package generic_fifo_pkg;

package body generic_fifo_pkg is
  constant EMPTY_FIFO : fifo_t := (data => (others => FILL), head => 0, tail => 0, count => 0);

  function bump(i : index_t) return index_t is
  begin
    if i = index_t'high then
      return 0;
    end if;
    return i + 1;
  end function;

  function is_full(f : fifo_t) return boolean is
  begin
    return f.count = DEPTH;
  end function;

  function is_empty(f : fifo_t) return boolean is
  begin
    return f.count = 0;
  end function;

  function push(f : fifo_t; item : element_t) return fifo_t is
    variable r : fifo_t := f;
  begin
    if not is_full(f) then
      r.data(f.tail) := item;
      r.tail := bump(f.tail);
      r.count := f.count + 1;
    end if;
    return r;
  end function;

  function pop(f : fifo_t) return fifo_t is
    variable r : fifo_t := f;
  begin
    if not is_empty(f) then
      r.head := bump(f.head);
      r.count := f.count - 1;
    end if;
    return r;
  end function;

  function peek(f : fifo_t) return element_t is
  begin
    return f.data(f.head);
  end function;
end package body generic_fifo_pkg;
