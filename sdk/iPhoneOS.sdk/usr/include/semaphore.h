/* cerise: <semaphore.h> (POSIX named semaphores). */
#ifndef _CERISE_SEMAPHORE_H_
#define _CERISE_SEMAPHORE_H_
#include <sys/cdefs.h>
#include <fcntl.h>
typedef int sem_t;
#define SEM_FAILED ((sem_t *)-1)
__BEGIN_DECLS
int sem_close(sem_t *);
int sem_destroy(sem_t *);
int sem_getvalue(sem_t *__restrict, int *__restrict);
int sem_init(sem_t *, int, unsigned int);
sem_t *sem_open(const char *, int, ...);
int sem_post(sem_t *);
int sem_trywait(sem_t *);
int sem_unlink(const char *);
int sem_wait(sem_t *);
__END_DECLS
#endif
