#include <jni.h>
#include <stdint.h>
#include <stddef.h>
// Original wrapper declarations; no vendor SDK code.
extern void *si_create(void);
extern void si_destroy(void *);
extern char *si_frame(void *, double, const double *);
extern char *si_control(void *, int, double);
extern void si_string_free(char *);
static jstring result(JNIEnv *env, char *s) {
    if (!s) return (*env)->NewStringUTF(env, "");
    jstring out = (*env)->NewStringUTF(env, s);
    si_string_free(s);
    return out;
}
JNIEXPORT jlong JNICALL Java_dev_viture_keyboard_NativeEngine_create(JNIEnv *env, jobject self) {
    (void)env; (void)self; return (jlong)(intptr_t)si_create();
}
JNIEXPORT void JNICALL Java_dev_viture_keyboard_NativeEngine_destroy(JNIEnv *env, jobject self, jlong h) {
    (void)env; (void)self; si_destroy((void *)(intptr_t)h);
}
JNIEXPORT jstring JNICALL Java_dev_viture_keyboard_NativeEngine_frame(JNIEnv *env, jobject self, jlong h, jdouble time, jdoubleArray a) {
    (void)self;
    if (!a || (*env)->GetArrayLength(env, a) != 40) {
        jclass exception = (*env)->FindClass(env, "java/lang/IllegalArgumentException");
        (*env)->ThrowNew(env, exception, "Expected 40 doubles");
        return NULL;
    }
    double samples[40];
    (*env)->GetDoubleArrayRegion(env, a, 0, 40, samples);
    if ((*env)->ExceptionCheck(env)) return NULL;
    return result(env, si_frame((void *)(intptr_t)h, time, samples));
}
JNIEXPORT jstring JNICALL Java_dev_viture_keyboard_NativeEngine_control(JNIEnv *env, jobject self, jlong h, jint command, jdouble time) {
    (void)self; return result(env, si_control((void *)(intptr_t)h, command, time));
}
