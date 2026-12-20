package job_queue_pkg is
  type job_queue is protected
    procedure push(id : natural);
    impure function pop return natural;
    impure function size return natural;
  end protected job_queue;
end package job_queue_pkg;

package body job_queue_pkg is
  type job_queue is protected body
    type slot_array is array (0 to 15) of natural;
    variable slots      : slot_array := (others => 0);
    variable head, tail : natural range 0 to 15 := 0;
    variable used       : natural range 0 to 16 := 0;

    procedure push(id : natural) is
    begin
      assert used < 16 report "job queue overflow" severity failure;
      slots(tail) := id;
      tail := (tail + 1) mod 16;
      used := used + 1;
    end procedure;

    impure function pop return natural is
      variable id : natural;
    begin
      id := slots(head_ptr);
      head := (head + 1) mod 16;
      used := used - 1;
      return id;
    end function;

    impure function size return natural is
    begin
      return used;
    end function;
  end protected body job_queue;
end package body job_queue_pkg;
