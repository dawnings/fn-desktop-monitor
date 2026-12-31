// One isolated RTSP input per process. URL is read only from an anonymous pipe.
#include <libavformat/avformat.h>
#include <libavcodec/avcodec.h>
#include <libswscale/swscale.h>
#include <sys/prctl.h>
#include <signal.h>
#include <unistd.h>
#include <time.h>
int main(int argc,char**argv){
 if(argc!=3||prctl(PR_SET_PDEATHSIG,SIGKILL)||getppid()==1)return 1;
 av_log_set_level(AV_LOG_QUIET);
 char url[2049]; if(!fgets(url,sizeof url,stdin)||strncmp(url,"rtsp://",7))return 1;
 int w=atoi(argv[1]),h=atoi(argv[2]);
 AVFormatContext*f=NULL;AVDictionary*opts=NULL;
 av_dict_set(&opts,"rtsp_transport","tcp",0);av_dict_set(&opts,"timeout","4000000",0);
 av_dict_set(&opts,"allowed_media_types","video",0);
 if(avformat_open_input(&f,url,av_find_input_format("rtsp"),&opts)<0||avformat_find_stream_info(f,NULL)<0)return 2;
 const AVCodec*code=NULL;int stream=av_find_best_stream(f,AVMEDIA_TYPE_VIDEO,-1,-1,&code,0);
 if(stream<0)return 3;
 AVCodecContext*c=avcodec_alloc_context3(code);
 if(!c||avcodec_parameters_to_context(c,f->streams[stream]->codecpar)<0)return 4;
 c->thread_count=1;if(avcodec_open2(c,code,NULL)<0)return 5;
 AVPacket*p=av_packet_alloc();AVFrame*v=av_frame_alloc();struct SwsContext*scale=NULL;
 uint8_t*out[4]={av_malloc(w*h*3+64)};int lines[4]={w*3};
 while(av_read_frame(f,p)>=0){
  if(p->stream_index==stream&&avcodec_send_packet(c,p)>=0){
   while(avcodec_receive_frame(c,v)>=0){
    scale=sws_getCachedContext(scale,v->width,v->height,v->format,w,h,AV_PIX_FMT_RGB24,SWS_FAST_BILINEAR,NULL,NULL,NULL);
    if(!scale||sws_scale(scale,(const uint8_t*const*)v->data,v->linesize,0,v->height,out,lines)!=h)return 6;
    if(fwrite(out[0],1,w*h*3,stdout)!=w*h*3||fflush(stdout))return 7;
   }
  }
  av_packet_unref(p);
 }
 return 0;
}
