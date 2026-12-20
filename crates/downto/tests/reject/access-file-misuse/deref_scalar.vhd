entity frame_counter is
end entity frame_counter;

architecture sim of frame_counter is
  type frame is record
    seq  : natural;
    size : natural;
  end record;
  type frame_ptr is access frame;
begin
  count : process is
    variable f     : frame_ptr;
    variable total : natural := 0;
  begin
    for n in 1 to 3 loop
      f := new frame'(seq => n, size => 64 * n);
      total := total + f.all.size;
      deallocate(f);
    end loop;
    report "bytes " & integer'image(total.all);
    wait;
  end process count;
end architecture sim;
