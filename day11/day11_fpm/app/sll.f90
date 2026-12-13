module linked_list_mod
  use iso_fortran_env, only: int64
  use ranges
  implicit none
  private
  public :: node_t, push_front, print_list, sll_filter, free_list

  type :: node_t
    type(range) :: value
    type(node_t), pointer :: next => null()
  end type node_t

contains

  function sll_filter(r) 
    type(range),allocatable,intent(in) :: r(:)
    type(range),allocatable :: sll_filter(:)
    type(node_t), pointer :: head => null()
    type(node_t), pointer :: curr
    integer(int64) :: last,tvmin,tvmax
    integer :: i, count
    tvmin = r(1)%vmin
    tvmax = r(1)%vmax
    do i=1,size(r)
        if (r(i)%vmin < tvmin) then
                tvmin = r(i)%vmin
        endif
        if (r(i)%vmax > tvmax) then
                tvmax = r(i)%vmax
        endif
    end do
    write(*,*)'{',tvmin,' - ',tvmax,'}'
    do i=1,size(r)
        call push_front(head, r(i))
    end do

    curr => head
    count = 0
    do while (associated(curr))
        count = count + 1
        curr => curr%next
    end do
    allocate(sll_filter(count))
    count = 0 
    curr => head
    last = -1000000000
    do while (associated(curr))
        count = count + 1
        if ( curr%value%vmin - last < 1) then
                write(*,*)'!!! broken'
        end if
        last = curr%value%vmax
        sll_filter(count) = curr%value
        sll_filter(count)%count = sll_filter(count)%vmax - sll_filter(count)%vmin + 1
        curr => curr%next
    end do
    
    call free_list(head)
  end function

        ! Insert a new node where needed
  subroutine push_front(head, val)
    type(node_t), pointer, intent(inout) :: head
    type(node_t), pointer :: next_node
    type(range), intent(in) :: val
    type(node_t), pointer :: new_node
    type(node_t), pointer :: prepend_first_node => null()
    type(node_t), pointer :: prepend_last_node => null()
    prepend_first_node => null()
    prepend_last_node => null()

    allocate(new_node)
    new_node%value%vmin = val%vmin
    new_node%value%vmax = val%vmax

    
    do while( 1==1 )
    if (.not.associated(head)) then
        new_node%next => head
        head => new_node
        exit
    end if
    if (head%value%vmin > new_node%value%vmax) then
        new_node%next => head
        head => new_node
        exit
    end if
    if (head%value%vmin <= new_node%value%vmax &
        .and. head%value%vmin >= new_node%value%vmin &
        .and. head%value%vmax >= new_node%value%vmax) then
        head%value%vmin = new_node%value%vmin
        exit
    end if
    if (head%value%vmin <= new_node%value%vmin &
        .and. head%value%vmax >= new_node%value%vmax) then
        exit
    end if
    if (head%value%vmax >= new_node%value%vmin &
        .and. head%value%vmax < new_node%value%vmax) then
        new_node%value%vmin= min(head%value%vmin, new_node%value%vmin)
        new_node%value%vmax= max(head%value%vmax, new_node%value%vmax)
        next_node => head%next
        deallocate(head)
        head => next_node
        cycle
    end if
    if (head%value%vmax < new_node%value%vmin) then
        next_node => head%next
        if (.not.associated(prepend_last_node)) then
                prepend_first_node => head
                prepend_last_node => head
                prepend_last_node%next => null()
        else
                prepend_last_node%next => head
                prepend_last_node => head
                prepend_last_node%next => null()
        end if
        head => next_node
        cycle
    end if
    end do

    if (associated(prepend_last_node)) then
          prepend_last_node%next => head
          head => prepend_first_node
    end if
  end subroutine push_front

  ! Traverse and print all elements
  subroutine print_list(head)
    type(node_t), pointer, intent(in) :: head
    type(node_t), pointer :: curr

    curr => head
    do while (associated(curr))
      write(*, '(i0)', advance='no') curr%value%vmin,curr%value%vmax
      if (associated(curr%next)) write(*, '(a)', advance='no') ' -> '
      curr => curr%next
    end do
    print *, ''
  end subroutine print_list

  ! Release all dynamically allocated nodes to prevent leaks
  subroutine free_list(head)
    type(node_t), pointer, intent(inout) :: head
    type(node_t), pointer :: curr, next_node

    curr => head
    do while (associated(curr))
      next_node => curr%next
      deallocate(curr)
      curr => next_node
    end do
    head => null()
  end subroutine free_list

end module linked_list_mod

