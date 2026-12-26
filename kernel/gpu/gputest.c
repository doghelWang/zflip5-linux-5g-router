/* Computes on the graphics chip and checks every result. gcc -O2 gputest.c -o gputest -lEGL -lGLESv2 */
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <time.h>
#include <EGL/egl.h>
#include <EGL/eglext.h>
#include <GLES3/gl31.h>
static double now(void){struct timespec t;clock_gettime(CLOCK_MONOTONIC,&t);return t.tv_sec+t.tv_nsec/1e9;}
static const char *S="#version 310 es\nlayout(local_size_x=64) in;\nlayout(std430,binding=0) buffer B{uint v[];};uniform int R;\nvoid main(){uint i=gl_GlobalInvocationID.x,x=v[i];for(int k=0;k<R;k++){x^=x<<13;x^=x>>17;x^=x<<5;}v[i]=x;}";
int main(int c,char**a){int n=1<<20,R=c>1?atoi(a[1]):1000,rep=c>2?atoi(a[2]):1;
	PFNEGLGETPLATFORMDISPLAYEXTPROC gp=(void*)eglGetProcAddress("eglGetPlatformDisplayEXT");
	EGLDisplay d=gp(EGL_PLATFORM_SURFACELESS_MESA,EGL_DEFAULT_DISPLAY,0); EGLint M,m; if(!eglInitialize(d,&M,&m)){printf("no EGL %x\n",eglGetError());return 1;}
	eglBindAPI(EGL_OPENGL_ES_API); EGLint ca[]={EGL_SURFACE_TYPE,0,EGL_RENDERABLE_TYPE,EGL_OPENGL_ES3_BIT,EGL_NONE},cn; EGLConfig cf=0; eglChooseConfig(d,ca,&cf,1,&cn);
	EGLint xa[]={EGL_CONTEXT_MAJOR_VERSION,3,EGL_CONTEXT_MINOR_VERSION,1,EGL_NONE}; EGLContext x=eglCreateContext(d,cn?cf:0,0,xa); if(!x||!eglMakeCurrent(d,0,0,x)){printf("no context %x\n",eglGetError());return 1;}
	printf("%s | %s\n",glGetString(GL_RENDERER),glGetString(GL_VERSION)); fflush(stdout);
	GLuint s=glCreateShader(GL_COMPUTE_SHADER); glShaderSource(s,1,&S,0); glCompileShader(s); GLint ok; glGetShaderiv(s,GL_COMPILE_STATUS,&ok); if(!ok){char l[500];glGetShaderInfoLog(s,500,0,l);puts(l);return 1;}
	GLuint p=glCreateProgram(); glAttachShader(p,s); glLinkProgram(p); glUseProgram(p); glUniform1i(glGetUniformLocation(p,"R"),R);
	unsigned *v=malloc(4*n),*w=malloc(4*n); for(int i=0;i<n;i++)v[i]=w[i]=i*2654435761u+1; GLuint b; glGenBuffers(1,&b); glBindBuffer(GL_SHADER_STORAGE_BUFFER,b); glBufferData(GL_SHADER_STORAGE_BUFFER,4*n,v,GL_DYNAMIC_COPY); glBindBufferBase(GL_SHADER_STORAGE_BUFFER,0,b); glFinish();
	double t=now(); for(int r=0;r<rep;r++){glDispatchCompute(n/64,1,1);glMemoryBarrier(GL_ALL_BARRIER_BITS);glFinish();} double g=now()-t;
	unsigned *q=glMapBufferRange(GL_SHADER_STORAGE_BUFFER,0,4*n,GL_MAP_READ_BIT); if(!q){printf("no result, gl error %x\n",glGetError());return 1;}
	int step=c>3?atoi(a[3]):1,bad=0,chk=0; t=now(); for(int i=0;i<n;i+=step){unsigned y=w[i];for(int k=0;k<R*rep;k++){y^=y<<13;y^=y>>17;y^=y<<5;}bad+=y!=q[i];chk++;} double cpu=(now()-t)*step;
	printf("GPU %.3f s, one CPU core %.2f s (%.0fx), %d results checked, %d wrong, gl error %x\n",g,cpu,cpu/g,chk,bad,glGetError()); return bad!=0; }
